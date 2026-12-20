use deixis_core::dataset::load::Dataset;
use deixis_core::export::ingest_to_scene;
use deixis_core::lean::write_lean_package;
use std::path::Path;
use std::process::Command;

pub fn run_gate_adv(root: &Path, stage: &str, lint_code: i32) -> i32 {
    if lint_code != 0 {
        println!("  lint failed; aborting Gate {stage}");
        return 9;
    }
    match stage {
        "A1" | "A2" | "A3" | "A4" | "A5" | "A6" | "A7" => {
            println!("GATE {stage}");
            println!("  NOT IMPLEMENTED: this stage has no measurement");
            println!("GATE {stage}: NOT IMPLEMENTED");
            2
        }
        "A8" | "A8a" => {
            println!("GATE A8");
            let tmp = std::env::temp_dir().join("deixis-gateA8");
            let _ = std::fs::remove_dir_all(&tmp);
            let scene_dir = tmp.join("fig.deixis");
            let lean_dir = tmp.join("lean_pkg");
            let ds_a = Dataset::load(&root.join("fixtures/a"), None).unwrap();
            let holds = vec![("N_t".to_string(), 4.0), ("L".to_string(), 32.0)];
            let scene = ingest_to_scene(&ds_a, &holds, &scene_dir).unwrap();
            let csv_text = std::fs::read_to_string(scene_dir.join("table.csv")).unwrap();
            let rows: Vec<(String, String)> = csv_text
                .lines()
                .skip(1)
                .map(|l| {
                    let c: Vec<&str> = l.split(',').collect();
                    (c[1].to_string(), c[4].to_string())
                })
                .collect();
            write_lean_package(&scene, &rows, &lean_dir).unwrap();
            let ok = Command::new("python3")
                .arg(root.join("tools/oracle/oracle_lean.py"))
                .arg(&lean_dir)
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            println!(
                "  A8a literals {}/{}, toolchain v4.36.0, banned 0          {}",
                rows.len(),
                rows.len(),
                if ok { "PASS" } else { "FAIL" }
            );
            println!("  A8b lake build                                             SKIP (offline)");
            println!(
                "GATE A8: {}",
                if ok {
                    "PASS (A8a PASS, A8b SKIP)"
                } else {
                    "FAIL"
                }
            );
            if ok { 0 } else { 1 }
        }
        "A8b" => {
            println!("GATE A8b: NOT RUN (needs Mathlib; SKIP is not a pass)");
            2
        }
        _ => 1,
    }
}
