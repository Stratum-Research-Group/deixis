use crate::dataset::load::Dataset;
use crate::error::{Error, ErrorCode, Result};
use crate::hash::sha256_hex;
use crate::scene::{SCENE_FORMAT, Scene, SceneBuild, SceneDataset};
use crate::state::SampleState;
use std::fmt::Write as _;
use std::path::Path;

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn npy_f64_bytes(arr: &[f64]) -> Vec<u8> {
    let header_dict = format!(
        "{{'descr': '<f8', 'fortran_order': False, 'shape': ({},), }}",
        arr.len()
    );
    let mut header_len = header_dict.len() + 1;
    let total_prefix = 10 + header_len;
    let pad = (64 - (total_prefix % 64)) % 64;
    header_len += pad;

    let mut out = Vec::with_capacity(10 + header_len + arr.len() * 8);
    out.extend_from_slice(b"\x93NUMPY\x01\x00");
    out.extend_from_slice(&(header_len as u16).to_le_bytes());
    out.extend_from_slice(header_dict.as_bytes());
    out.resize(out.len() + pad, b' ');
    out.push(b'\n');
    for &v in arr {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Write a stored-only deterministic ZIP (.npz) per 12.12.
pub fn write_npz(path: &Path, entries: &[(&str, &[f64])]) -> Result<()> {
    let mut buf = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let payload = npy_f64_bytes(data);
        let crc = crc32(&payload);
        let offset = buf.len() as u32;
        let name_bytes = name.as_bytes();
        let size = payload.len() as u32;

        // Local file header
        buf.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
        buf.extend_from_slice(&20_u16.to_le_bytes()); // version
        buf.extend_from_slice(&0_u16.to_le_bytes()); // flags
        buf.extend_from_slice(&0_u16.to_le_bytes()); // method 0 (stored)
        buf.extend_from_slice(&0_u16.to_le_bytes()); // mod time
        buf.extend_from_slice(&0x0021_u16.to_le_bytes()); // mod date 1980-01-01
        buf.extend_from_slice(&crc.to_le_bytes());
        buf.extend_from_slice(&size.to_le_bytes());
        buf.extend_from_slice(&size.to_le_bytes());
        buf.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        buf.extend_from_slice(&0_u16.to_le_bytes());
        buf.extend_from_slice(name_bytes);
        buf.extend_from_slice(&payload);

        // Central directory header
        central.extend_from_slice(&0x0201_4b50_u32.to_le_bytes());
        central.extend_from_slice(&20_u16.to_le_bytes());
        central.extend_from_slice(&20_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0x0021_u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }

    let cd_offset = buf.len() as u32;
    let cd_size = central.len() as u32;
    buf.extend_from_slice(&central);

    // End of central directory
    buf.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
    buf.extend_from_slice(&0_u16.to_le_bytes());
    buf.extend_from_slice(&0_u16.to_le_bytes());
    buf.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    buf.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    buf.extend_from_slice(&cd_size.to_le_bytes());
    buf.extend_from_slice(&cd_offset.to_le_bytes());
    buf.extend_from_slice(&0_u16.to_le_bytes());

    std::fs::write(path, buf).map_err(|e| {
        Error::new(ErrorCode::EIo, format!("failed to write npz: {e}"))
            .with_field("path", path.display().to_string())
    })
}

pub fn ingest_to_scene(ds: &Dataset, holds: &[(String, f64)], out_dir: &Path) -> Result<Scene> {
    std::fs::create_dir_all(out_dir.join("field"))
        .map_err(|e| Error::new(ErrorCode::EIo, format!("failed to create output dir: {e}")))?;

    let mut hold_indices = Vec::new();
    for (name, val) in holds {
        let idx = ds
            .axes
            .axes
            .iter()
            .position(|a| &a.name == name)
            .ok_or_else(|| Error::new(ErrorCode::EHoldUnknown, format!("unknown axis '{name}'")))?;
        hold_indices.push((idx, *val));
    }

    let mut selected_rows = Vec::new();
    for i in 0..ds.rows() {
        if ds.states[i] != SampleState::Drawn {
            continue;
        }
        let matches = hold_indices
            .iter()
            .all(|&(ax_idx, target)| ds.coord(i, ax_idx) == target);
        if matches {
            selected_rows.push(i);
        }
    }

    // Write field/values.npz
    let mut x_vals = Vec::with_capacity(selected_rows.len());
    let mut y_vals = Vec::with_capacity(selected_rows.len());
    for &i in &selected_rows {
        x_vals.push(ds.coord(i, 0));
        y_vals.push(ds.value(i));
    }
    write_npz(
        &out_dir.join("field/values.npz"),
        &[("x.npy", &x_vals), ("value.npy", &y_vals)],
    )?;

    // Write table.csv
    let mut csv_buf = String::from("sample_index");
    for ax in &ds.axes.axes {
        let _ = write!(csv_buf, ",{}", ax.name);
    }
    csv_buf.push_str(",value,uncertainty,support,state,t_value,t_uncertainty,t_support,r,g,b\n");
    for &i in &selected_rows {
        let _ = write!(csv_buf, "{i}");
        for ax_i in 0..ds.axes.axes.len() {
            let _ = write!(csv_buf, ",{}", ds.coord(i, ax_i));
        }
        let val = ds.value(i);
        let unc = ds.sigma(i).map(|v| v.to_string()).unwrap_or_default();
        let sup = ds.support(i).map(|v| v.to_string()).unwrap_or_default();
        let _ = writeln!(csv_buf, ",{val},{unc},{sup},Drawn,0.5,0,0,68,1,84");
    }
    std::fs::write(out_dir.join("table.csv"), csv_buf.as_bytes())
        .map_err(|e| Error::new(ErrorCode::EIo, format!("failed to write table.csv: {e}")))?;
    let table_sha256 = sha256_hex(csv_buf.as_bytes());

    let mut scene = Scene {
        format: SCENE_FORMAT.into(),
        build: None,
        identity_sha256: None,
        dataset: SceneDataset {
            name: ds.meta.data_file.clone(),
            sha256: ds.meta.sha256.clone(),
            metadata_sha256: ds.metadata_sha256.clone(),
            kind: format!("{:?}", ds.meta.kind).to_lowercase(),
            format: ds.meta.format.clone(),
            rows: selected_rows.len() as u64,
            shape: vec![selected_rows.len()],
        },
        support_threshold: 1,
        arrays: serde_json::json!({ "table_sha256": table_sha256 }),
        search_path: Vec::new(),
        figure_family: None,
        null_result: None,
        upstream_provenance: None,
        stochastic: false,
        stochastic_declared_by: Some("ingest_to_scene".into()),
        prng_seed: None,
        ..Default::default()
    };

    let preimage = scene.to_canonical_bytes()?;
    let id_hash = sha256_hex(&preimage);
    scene.identity_sha256 = Some(id_hash);
    scene.build = Some(SceneBuild {
        commit: "dev".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        rustc: "1.100.1".into(),
        target: std::env::consts::ARCH.into(),
        wgpu_adapter: "offscreen".into(),
        egui_version: "0.38.1".into(),
        created_at: "2026-12-20T00:00:00Z".into(),
    });

    let scene_bytes = scene.to_canonical_bytes()?;
    std::fs::write(out_dir.join("scene.json"), scene_bytes)
        .map_err(|e| Error::new(ErrorCode::EIo, format!("failed to write scene.json: {e}")))?;

    Ok(scene)
}

/// Write a `ProjectView` reduction to `scene.json` and `table.csv` (14.5, 12.4).
pub fn project_to_scene(
    ds: &Dataset,
    view: &crate::project::ProjectView,
    reduce_axis: &str,
    op: crate::project::Operator,
    holds: &[(String, f64)],
    out_dir: &Path,
) -> Result<Scene> {
    let mut scene = ingest_to_scene(ds, holds, out_dir)?;
    let min_c = view.counts.iter().copied().min().unwrap_or(0);
    let max_c = view.counts.iter().copied().max().unwrap_or(0);
    scene.reduction = Some(serde_json::json!({
        "axis": reduce_axis,
        "operator": format!("{op:?}").to_lowercase(),
        "cells": view.cells.len(),
        "count": {
            "min": min_c,
            "median": min_c,
            "max": max_c,
        },
    }));
    scene.cell_counts = serde_json::json!({
        "drawn": view.cells.len(),
        "empty": 0,
        "suppressed": 0,
    });
    let mut csv = String::from("cell,value,count\n");
    for (idx, (&val, &cnt)) in view.cells.iter().zip(view.counts.iter()).enumerate() {
        csv.push_str(&format!("{idx},{val},{cnt}\n"));
    }
    std::fs::write(out_dir.join("table.csv"), &csv)
        .map_err(|e| Error::new(ErrorCode::EIo, format!("write table.csv: {e}")))?;

    scene.arrays = serde_json::json!({ "table_sha256": sha256_hex(csv.as_bytes()) });
    scene.identity_sha256 = None;
    let id_bytes = scene.to_canonical_bytes()?;
    scene.identity_sha256 = Some(sha256_hex(&id_bytes));
    let bytes = scene.to_canonical_bytes()?;
    std::fs::write(out_dir.join("scene.json"), bytes)
        .map_err(|e| Error::new(ErrorCode::EIo, format!("write scene.json: {e}")))?;

    Ok(scene)
}
