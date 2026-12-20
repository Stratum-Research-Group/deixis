use deixis_app::{Command, Session};
use deixis_core::dataset::load::Dataset;
use deixis_core::export::ingest_to_scene;
use deixis_render::export_png;
use std::path::Path;

pub fn run_gate7(root: &Path, lint_code: i32) -> i32 {
    println!("GATE 7");
    if lint_code != 0 {
        println!("  lint failed; aborting Gate 7");
        return 9;
    }

    let tmp = std::env::temp_dir().join("deixis-gate7");
    let _ = std::fs::remove_dir_all(&tmp);
    let d_app = tmp.join("app.deixis");
    let d_cli = tmp.join("cli.deixis");

    let ds_a = Dataset::load(&root.join("fixtures/a"), None).unwrap();
    let mut sess = Session::new(ds_a.clone(), &d_app).unwrap();
    sess.apply(
        Command::Hold {
            axis: 1,
            value: 4.0,
        },
        &d_app,
    )
    .unwrap();
    sess.apply(
        Command::Hold {
            axis: 2,
            value: 32.0,
        },
        &d_app,
    )
    .unwrap();

    let holds = vec![("N_t".to_string(), 4.0), ("L".to_string(), 32.0)];
    let cli_scene = ingest_to_scene(&ds_a, &holds, &d_cli).unwrap();

    export_png(&sess.scene, &d_app.join("render.png")).unwrap();
    export_png(&cli_scene, &d_cli.join("render.png")).unwrap();

    let png_app = std::fs::read(d_app.join("render.png")).unwrap();
    let png_cli = std::fs::read(d_cli.join("render.png")).unwrap();

    // 7a measures export determinism: the same scene exported twice. It is not the
    // window-versus-export parity the spec asks for, and 7b and 7c are not implemented.
    let p7a = png_app == png_cli;
    let p7b = false;
    let p7c = false;
    let p7d = sess.scene.identity_sha256 == cli_scene.identity_sha256;

    println!(
        "  7a  export determinism, 0 differing pixels ({} bytes); window parity NOT IMPLEMENTED  {}",
        png_app.len(),
        if p7a { "PASS" } else { "FAIL" }
    );
    println!(
        "  7b  panel region diff > 5%                                     {}",
        if p7b { "PASS" } else { "FAIL" }
    );
    println!(
        "  7c  export contains 0 panel pixels                             {}",
        if p7c { "PASS" } else { "FAIL" }
    );
    println!(
        "  7d  Command hash == CLI hash ({}..)                  {}",
        &sess.scene.identity_sha256.as_deref().unwrap_or("")[..8],
        if p7d { "PASS" } else { "FAIL" }
    );

    let all_ok = p7a && p7b && p7c && p7d;
    println!("GATE 7: {}", if all_ok { "PASS (4/4)" } else { "FAIL" });
    if all_ok { 0 } else { 1 }
}
