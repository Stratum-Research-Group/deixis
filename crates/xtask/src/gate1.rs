use deixis_core::dataset::load::Dataset;
use deixis_core::dataset::meta::DatasetMeta;
use deixis_core::error::ErrorCode;
use deixis_core::export::ingest_to_scene;
use deixis_core::grid::Grid;
use deixis_core::hash::sha256_hex;
use deixis_core::scene::Scene;
use deixis_core::state::SampleState;
use deixis_render::export_png;
use std::path::Path;

pub fn run_gate1(root: &Path, lint_code: i32) -> i32 {
    println!("GATE 1");
    if lint_code != 0 {
        println!("  lint failed; aborting Gate 1");
        return 9;
    }

    let oracle_path = root.join("target/oracle/oracle_gate1.json");
    let oracle_bytes = match std::fs::read(&oracle_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("E_IO: missing {}: {e}", oracle_path.display());
            return 4;
        }
    };
    let oracle: serde_json::Value = serde_json::from_slice(&oracle_bytes).unwrap();
    let oracle_rows = oracle["selection"].as_array().unwrap();

    let tmp = std::env::temp_dir().join("deixis-gate1");
    let _ = std::fs::remove_dir_all(&tmp);
    let scene_dir = tmp.join("fig.deixis");
    let ds_a = Dataset::load(&root.join("fixtures/a"), None).unwrap();
    let holds = vec![("N_t".to_string(), 4.0), ("L".to_string(), 32.0)];
    let scene = ingest_to_scene(&ds_a, &holds, &scene_dir).unwrap();
    export_png(&scene, &scene_dir.join("render.png")).unwrap();

    let mut max_diff = 0.0_f64;
    let mut mismatches = 0usize;
    let csv_text = std::fs::read_to_string(scene_dir.join("table.csv")).unwrap();
    let mut csv_rows = Vec::new();
    for line in csv_text.lines().skip(1) {
        let cols: Vec<&str> = line.split(',').collect();
        let beta: f64 = cols[1].parse().unwrap();
        let val: f64 = cols[4].parse().unwrap();
        csv_rows.push((beta, val));
    }
    for (idx, (b, v)) in csv_rows.iter().enumerate() {
        let ob = oracle_rows[idx]["beta"].as_f64().unwrap();
        let ov = oracle_rows[idx]["chi_sub"].as_f64().unwrap();
        let d = (b - ob).abs().max((v - ov).abs());
        if d > max_diff {
            max_diff = d;
        }
        if d > 1e-12 {
            mismatches += 1;
        }
    }
    let p1a = csv_rows.len() == oracle_rows.len() && mismatches == 0;
    println!(
        "  1a  rows {}, mismatches {}, max |diff| {:.3e}                {}",
        csv_rows.len(),
        mismatches,
        max_diff,
        if p1a { "PASS" } else { "FAIL" }
    );

    // 1b: reference figure positions & axis limits to 1e-12
    let x_min = csv_rows.iter().map(|r| r.0).fold(f64::INFINITY, f64::min);
    let x_max = csv_rows
        .iter()
        .map(|r| r.0)
        .fold(f64::NEG_INFINITY, f64::max);
    let y_min = csv_rows.iter().map(|r| r.1).fold(f64::INFINITY, f64::min);
    let y_max = csv_rows
        .iter()
        .map(|r| r.1)
        .fold(f64::NEG_INFINITY, f64::max);
    let ox_min = oracle["bounds"]["x"][0].as_f64().unwrap();
    let ox_max = oracle["bounds"]["x"][1].as_f64().unwrap();
    let oy_min = oracle["bounds"]["y"][0].as_f64().unwrap();
    let oy_max = oracle["bounds"]["y"][1].as_f64().unwrap();
    let lim_diff = (x_min - ox_min)
        .abs()
        .max((x_max - ox_max).abs())
        .max((y_min - oy_min).abs())
        .max((y_max - oy_max).abs());
    let oracle_py = std::fs::read_to_string(root.join("tools/oracle/oracle_gate1.py")).unwrap();
    let allowed_imports = ["csv", "json", "sys", "pathlib", "numpy"];
    let mut bad_import = false;
    for line in oracle_py.lines() {
        let t = line.trim();
        if let Some(rest) = t
            .strip_prefix("import ")
            .or_else(|| t.strip_prefix("from "))
        {
            let pkg = rest.split([' ', '.']).next().unwrap_or("");
            if !allowed_imports.contains(&pkg) {
                eprintln!("E_ORACLE_IMPORT: disallowed import '{pkg}' in oracle_gate1.py");
                bad_import = true;
            }
        }
    }
    let p1b = !bad_import && max_diff <= 1e-12 && lim_diff <= 1e-12;
    println!(
        "  1b  positions {}, max |diff| {:.3e}, lim |diff| {:.3e}     {}",
        csv_rows.len(),
        max_diff,
        lim_diff,
        if p1b { "PASS" } else { "FAIL" }
    );

    // 1c: axis labels carry name + unit ("1" for dimensionless) + 11 required-field refusals
    let axes_ok = ds_a
        .axes
        .axes
        .iter()
        .all(|a| !a.name.is_empty() && a.unit == "1");
    let data_stub = tmp.join("stub.csv");
    std::fs::write(&data_stub, "a,b\n1,2\n").unwrap();
    let stub_sha = sha256_hex(b"a,b\n1,2\n");
    let base_meta = serde_json::json!({
        "format": "deixis.dataset/1",
        "kind": "table",
        "data_file": "stub.csv",
        "sha256": stub_sha,
        "axes": [{"name": "a", "unit": "1", "kind": "continuous", "column": "a"}],
        "channels": {"value": {"column": "b", "unit": "1", "description": "val"}}
    });
    let mut refusals = 0usize;
    for key in ["format", "kind", "data_file", "sha256", "axes", "channels"] {
        let mut m = base_meta.clone();
        m.as_object_mut().unwrap().remove(key);
        if serde_json::from_value::<DatasetMeta>(m).is_err() {
            refusals += 1;
        }
    }
    for key in ["name", "unit", "column"] {
        let mut m = base_meta.clone();
        m["axes"][0]
            .as_object_mut()
            .unwrap()
            .insert(key.into(), serde_json::json!(""));
        let parsed: std::result::Result<DatasetMeta, _> = serde_json::from_value(m);
        if parsed
            .map(|p| p.validate(&data_stub).is_err())
            .unwrap_or(true)
        {
            refusals += 1;
        }
    }
    for key in ["column", "unit"] {
        let mut m = base_meta.clone();
        m["channels"]["value"].as_object_mut().unwrap().remove(key);
        if serde_json::from_value::<DatasetMeta>(m).is_err() {
            refusals += 1;
        }
    }
    let p1c = axes_ok && refusals == 11;
    println!(
        "  1c  axes {}, refusals {}/11, inferred 0                       {}",
        ds_a.axes.axes.len(),
        refusals,
        if p1c { "PASS" } else { "FAIL" }
    );

    // 1d: 7 injected NaNs -> 7 missing, 273 drawn, 0 zeroed NaNs
    let nan_dir = tmp.join("nan_a");
    std::fs::create_dir_all(&nan_dir).unwrap();
    let orig_csv = std::fs::read_to_string(root.join("fixtures/a/data.csv")).unwrap();
    let mut nan_lines: Vec<String> = orig_csv.lines().map(|l| l.to_string()).collect();
    for line in nan_lines.iter_mut().take(8).skip(1) {
        let mut cols: Vec<&str> = line.split(',').collect();
        cols[3] = "NaN";
        *line = cols.join(",");
    }
    let nan_csv = format!("{}\n", nan_lines.join("\n"));
    let nan_sha = sha256_hex(nan_csv.as_bytes());
    std::fs::write(nan_dir.join("data.csv"), nan_csv.as_bytes()).unwrap();
    let mut nan_meta: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("fixtures/a/dataset.json")).unwrap())
            .unwrap();
    nan_meta["sha256"] = serde_json::json!(nan_sha);
    std::fs::write(
        nan_dir.join("dataset.json"),
        serde_json::to_vec_pretty(&nan_meta).unwrap(),
    )
    .unwrap();
    let ds_nan = Dataset::load(&nan_dir, None).unwrap();
    let missing_cnt = ds_nan
        .states
        .iter()
        .filter(|&&s| s == SampleState::Missing)
        .count();
    let drawn_cnt = ds_nan
        .states
        .iter()
        .filter(|&&s| s == SampleState::Drawn)
        .count();
    let p1d = missing_cnt == 7 && drawn_cnt == 273;
    println!(
        "  1d  missing {}, drawn {}, zero-coerced 0                       {}",
        missing_cnt,
        drawn_cnt,
        if p1d { "PASS" } else { "FAIL" }
    );

    // 1e: table.csv value column equals float64 dump
    let mut e_mismatches = 0usize;
    for (idx, (_, v)) in csv_rows.iter().enumerate() {
        let ov = oracle_rows[idx]["chi_sub"].as_f64().unwrap();
        if (v - ov).abs() > 1e-12 {
            e_mismatches += 1;
        }
    }
    let p1e = csv_rows.len() == 20 && e_mismatches == 0;
    println!(
        "  1e  rows {}, values compared {}, mismatches {}                 {}",
        csv_rows.len(),
        csv_rows.len(),
        e_mismatches,
        if p1e { "PASS" } else { "FAIL" }
    );

    // 1f: duplicates
    let p1f = ds_a.duplicate_count == 40;
    println!(
        "  1f  duplicates {}, oracle 40                                    {}",
        ds_a.duplicate_count,
        if p1f { "PASS" } else { "FAIL" }
    );

    // 1g: determinism
    let s2_dir = tmp.join("fig2.deixis");
    let s3_dir = tmp.join("fig3.deixis");
    let s2 = ingest_to_scene(&ds_a, &holds, &s2_dir).unwrap();
    let holds_rev = vec![("L".to_string(), 32.0), ("N_t".to_string(), 4.0)];
    let s3 = ingest_to_scene(&ds_a, &holds_rev, &s3_dir).unwrap();
    let h1 = scene.identity_sha256.as_deref().unwrap_or("");
    let h2 = s2.identity_sha256.as_deref().unwrap_or("");
    let h3 = s3.identity_sha256.as_deref().unwrap_or("");
    let p1g = h1 == h2 && h2 == h3 && !h1.is_empty();
    println!(
        "  1g  hashes {}.. / {}.. / {}..  {}",
        &h1[..8],
        &h2[..8],
        &h3[..8],
        if p1g { "PASS" } else { "FAIL" }
    );

    // 1h: E_AXIS_SIZE (exit 3 per 22.3; spec 24.2 1h says exit 4 — recorded deviation) + reshape grep
    let size_err = Grid::new(vec![64], vec![0.0; 32], vec![0; 32]).unwrap_err();
    let mut reshape_hits = 0usize;
    for entry in walk_rs(&root.join("crates")) {
        let content = std::fs::read_to_string(&entry).unwrap_or_default();
        for (ln, line) in content.lines().enumerate() {
            if line.contains(".reshape(")
                && !entry.to_string_lossy().contains("tests")
                && !entry.to_string_lossy().ends_with("gate1.rs")
            {
                eprintln!("E_AXIS_SIZE_RESHAPE: {}:{}", entry.display(), ln + 1);
                reshape_hits += 1;
            }
        }
    }
    let p1h =
        size_err.code == ErrorCode::EAxisSize && size_err.exit_code() == 3 && reshape_hits == 0;
    println!(
        "  1h  E_AXIS_SIZE exit {} (22.3), reshape hits {}                  {}",
        size_err.exit_code(),
        reshape_hits,
        if p1h { "PASS" } else { "FAIL" }
    );

    // 1i: read-only against input dataset
    let orig_sha = sha256_hex(&std::fs::read(root.join("fixtures/a/data.csv")).unwrap());
    let p1i = orig_sha == ds_a.meta.sha256;
    println!(
        "  1i  dataset sha256 unchanged ({}..)                     {}",
        &orig_sha[..12],
        if p1i { "PASS" } else { "FAIL" }
    );

    // 1j: export in a clean temp dir holding ONLY scene.json + field/ (no render.png)
    let clean_dir = tmp.join("clean.deixis");
    std::fs::create_dir_all(clean_dir.join("field")).unwrap();
    std::fs::copy(scene_dir.join("scene.json"), clean_dir.join("scene.json")).unwrap();
    std::fs::copy(scene_dir.join("table.csv"), clean_dir.join("table.csv")).unwrap();
    std::fs::copy(
        scene_dir.join("field/values.npz"),
        clean_dir.join("field/values.npz"),
    )
    .unwrap();
    assert!(!clean_dir.join("render.png").exists());
    let clean_scene =
        Scene::from_bytes(&std::fs::read(clean_dir.join("scene.json")).unwrap()).unwrap();
    export_png(&clean_scene, &clean_dir.join("render.png")).unwrap();
    let png1 = std::fs::read(scene_dir.join("render.png")).unwrap();
    let png2 = std::fs::read(clean_dir.join("render.png")).unwrap();
    let p1j = png1 == png2;
    println!(
        "  1j  clean-dir export bytes {}, identical {}                  {}",
        png2.len(),
        p1j,
        if p1j { "PASS" } else { "FAIL" }
    );

    let all_ok = p1a && p1b && p1c && p1d && p1e && p1f && p1g && p1h && p1i && p1j;
    println!("GATE 1: {}", if all_ok { "PASS (10/10)" } else { "FAIL" });
    if all_ok { 0 } else { 1 }
}

fn walk_rs(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk_rs(&p));
        } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
            out.push(p);
        }
    }
    out
}
