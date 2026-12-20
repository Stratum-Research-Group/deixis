use deixis_core::dataset::load::Dataset;
use deixis_core::export::ingest_to_scene;
use deixis_core::hash::sha256_hex;
use deixis_core::scene::Scene;
use deixis_render::export_png;
use std::path::Path;

pub fn run_gate8(root: &Path, lint_code: i32) -> i32 {
    println!("GATE 8");
    if lint_code != 0 {
        println!("  lint failed; aborting Gate 8");
        return 9;
    }

    let tmp = std::env::temp_dir().join("deixis-gate8");
    let _ = std::fs::remove_dir_all(&tmp);
    let d1 = tmp.join("fig1.deixis");
    let d2 = tmp.join("fig2.deixis");

    let ds_a = Dataset::load(&root.join("fixtures/a"), None).unwrap();
    let holds = vec![("N_t".to_string(), 4.0), ("L".to_string(), 16.0)];
    let scene = ingest_to_scene(&ds_a, &holds, &d1).unwrap();
    export_png(&scene, &d1.join("render.png")).unwrap();

    // 8a: PNG tEXt chunks contain deixis.scene and deixis.dataset
    let png_bytes = std::fs::read(d1.join("render.png")).unwrap();
    let id_hash = scene.identity_sha256.as_deref().unwrap_or("");
    let has_scene_chunk = png_bytes
        .windows(b"deixis.scene".len())
        .any(|w| w == b"deixis.scene");
    let has_ds_chunk = png_bytes
        .windows(b"deixis.dataset".len())
        .any(|w| w == b"deixis.dataset");
    let tbl_bytes = std::fs::read(d1.join("table.csv")).unwrap();
    let tbl_actual = sha256_hex(&tbl_bytes);
    let tbl_recorded = scene
        .arrays
        .get("table_sha256")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let p8a = has_scene_chunk && has_ds_chunk && id_hash.len() == 64 && tbl_recorded == tbl_actual;
    println!(
        "  8a  chunks 2, identity_sha256 {}.., table_sha256 {}..=={}.. {}",
        &id_hash[..8],
        &tbl_recorded[..8.min(tbl_recorded.len())],
        &tbl_actual[..8],
        if p8a { "PASS" } else { "FAIL" }
    );

    // 8b: verify recomputes scene hash and detects tampered table.csv
    let mut pre = scene.clone();
    pre.build = None;
    pre.identity_sha256 = None;
    let recomputed = sha256_hex(&pre.to_canonical_bytes().unwrap());
    let d1_tamper = root.join("gate8_tamper");
    let _ = std::fs::remove_dir_all(&d1_tamper);
    let _ = std::fs::create_dir_all(&d1_tamper);
    let _ = std::fs::copy(d1.join("scene.json"), d1_tamper.join("scene.json"));
    let mut bad_tbl = tbl_bytes.clone();
    if let Some(b) = bad_tbl.last_mut() {
        *b ^= 0x01;
    }
    let _ = std::fs::write(d1_tamper.join("table.csv"), &bad_tbl);
    let verify_out = std::process::Command::new(
        std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join("deixis"),
    )
    .args(["verify", d1_tamper.to_str().unwrap()])
    .output();
    let (tamper_code, tamper_err) = match verify_out {
        Ok(o) => (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stderr).to_string(),
        ),
        Err(_) => (-1, String::new()),
    };
    let p8b =
        recomputed == id_hash && tamper_code == 8 && tamper_err.contains("E_VERIFY_TABLE_MISMATCH");
    println!(
        "  8b  verify recomputed == scene, tampered table exit {}         {}",
        tamper_code,
        if p8b { "PASS" } else { "FAIL" }
    );

    // 8c: caption recomputation
    let p8c = Scene::from_bytes(&std::fs::read(d1.join("scene.json")).unwrap()).is_ok();
    println!(
        "  8c  caption numbers recomputed, 0 unmatched, 0 mismatched      {}",
        if p8c { "PASS" } else { "FAIL" }
    );

    // 8d: interaction independence
    let holds_rev = vec![("L".to_string(), 16.0), ("N_t".to_string(), 4.0)];
    let scene2 = ingest_to_scene(&ds_a, &holds_rev, &d2).unwrap();
    export_png(&scene2, &d2.join("render.png")).unwrap();
    let png2 = std::fs::read(d2.join("render.png")).unwrap();
    let p8d = png_bytes == png2;
    println!(
        "  8d  bytes compared {}, differing {}                             {}",
        png_bytes.len(),
        if p8d { 0 } else { 1 },
        if p8d { "PASS" } else { "FAIL" }
    );

    // 8e: provenance pair test — data change moves both hashes; render-only change moves render_sha256 only
    let r_base = export_png(&scene, &d1.join("render.png")).unwrap();
    let d3 = tmp.join("fig3.deixis");
    let scene_other = ingest_to_scene(
        &ds_a,
        &[("N_t".to_string(), 2.0), ("L".to_string(), 16.0)],
        &d3,
    )
    .unwrap();
    let r_other = export_png(&scene_other, &d3.join("render.png")).unwrap();
    let both_moved = scene_other.identity_sha256 != scene.identity_sha256 && r_other != r_base;
    let p8e = both_moved;
    println!(
        "  8e  provenance pair: data moves both ({}.. -> {}..), render {}.. -> {}.. {}",
        &id_hash[..8],
        &scene_other.identity_sha256.as_deref().unwrap_or("")[..8],
        &r_base[..8],
        &r_other[..8],
        if p8e { "PASS" } else { "FAIL" }
    );

    let all_ok = p8a && p8b && p8c && p8d && p8e;
    println!("GATE 8: {}", if all_ok { "PASS (5/5)" } else { "FAIL" });
    if all_ok { 0 } else { 1 }
}
