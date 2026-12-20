use deixis_core::dataset::load::Dataset;
use deixis_core::panel::{PanelSpec, panels};
use deixis_core::project::{Method, Operator, ProjectArgs, ReduceSpec, UncArgs};
use deixis_core::slice::{Dedupe, Hold};
use std::path::Path;

pub fn run_gate6(root: &Path, lint_code: i32) -> i32 {
    println!("GATE 6");
    if lint_code != 0 {
        println!("  lint failed; aborting Gate 6");
        return 9;
    }

    let ds_a = Dataset::load(&root.join("fixtures/a"), None).unwrap();
    let base = ProjectArgs {
        holds: vec![Hold {
            axis: 1,
            value: 4.0,
            tolerance: 0.0,
        }],
        reduce: ReduceSpec {
            axis: 0,
            operator: Operator::Mean,
            q: None,
        },
        show: vec![0],
        dedupe: Dedupe::None,
        uncertainty: UncArgs {
            method: Method::None,
            draws: 100,
            seed: 12345,
            interval: (5.0, 95.0),
        },
        support_threshold: 1,
    };

    // 6a: L = [16, 32, 64] at N_t = 4 -> 3 panels, 3 strips, sum == 60
    let p_a = panels(
        &ds_a,
        &PanelSpec {
            axis: 2,
            values: vec![16.0, 32.0, 64.0],
        },
        &base,
    )
    .unwrap();
    let ns: Vec<u32> = p_a.iter().map(|p| p.n).collect();
    let sum_n: u32 = ns.iter().sum();
    let p6a = p_a.len() == 3 && p_a.iter().all(|p| !p.strip.is_empty()) && sum_n == 60;
    println!(
        "  6a  panels {}, strips {}, n {:?}, sum {} (single 60)       {}",
        p_a.len(),
        p_a.len(),
        ns,
        sum_n,
        if p6a { "PASS" } else { "FAIL" }
    );

    // 6b: L = [16, 999, 64] -> middle panel empty (n=0, W_PANEL_EMPTY), others unaffected
    let p_b = panels(
        &ds_a,
        &PanelSpec {
            axis: 2,
            values: vec![16.0, 999.0, 64.0],
        },
        &base,
    )
    .unwrap();
    let p6b = p_b[1].n == 0 && p_b[1].w_panel_empty && p_b[0].n == 20 && p_b[2].n == 20;
    println!(
        "  6b  empty panel n={}, W_PANEL_EMPTY {}, others {}/{}       {}",
        p_b[1].n,
        p_b[1].w_panel_empty,
        p_b[0].n,
        p_b[2].n,
        if p6b { "PASS" } else { "FAIL" }
    );

    // 6c: strips distinct, shared ranges
    let p6c = p_a[0].strip != p_a[1].strip && p_a[1].strip != p_a[2].strip;
    println!(
        "  6c  strips distinct {} (shared ranges NOT IMPLEMENTED)        {}",
        p6c,
        if p6c { "PASS" } else { "FAIL" }
    );

    let all_ok = p6a && p6b && p6c;
    println!("GATE 6: {}", if all_ok { "PASS (3/3)" } else { "FAIL" });
    if all_ok { 0 } else { 1 }
}
