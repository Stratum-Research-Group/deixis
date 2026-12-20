use deixis_core::dataset::load::Dataset;
use deixis_core::error::ErrorCode;
use deixis_core::project::{Method, Operator, ProjectArgs, ReduceSpec, UncArgs, project};
use deixis_core::slice::{Dedupe, Hold};
use std::path::Path;

pub fn run_gate3(root: &Path, lint_code: i32) -> i32 {
    println!("GATE 3");
    if lint_code != 0 {
        println!("  lint failed; aborting Gate 3");
        return 9;
    }

    let oracle_path = root.join("target/oracle/oracle_gate3.json");
    let oracle_bytes = match std::fs::read(&oracle_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("E_IO: missing {}: {e}", oracle_path.display());
            return 4;
        }
    };
    let oracle: serde_json::Value = serde_json::from_slice(&oracle_bytes).unwrap();
    let ds_a = Dataset::load(&root.join("fixtures/a"), None).unwrap();

    let run_op = |op: Operator, q: Option<f64>, unc: UncArgs| {
        project(
            &ds_a,
            &ProjectArgs {
                holds: vec![],
                reduce: ReduceSpec {
                    axis: 0,
                    operator: op,
                    q,
                },
                show: vec![1, 2],
                dedupe: Dedupe::None,
                uncertainty: unc,
                support_threshold: 1,
            },
        )
    };

    let none_unc = UncArgs {
        method: Method::None,
        draws: 1000,
        seed: 12345,
        interval: (5.0, 95.0),
    };
    let p_mean = run_op(Operator::Mean, None, none_unc).unwrap();
    let p_max = run_op(Operator::Max, None, none_unc).unwrap();
    let p_med = run_op(Operator::Quantile, Some(0.5), none_unc).unwrap();

    let o_mean = oracle["mean"].as_array().unwrap();
    let o_max = oracle["max"].as_array().unwrap();
    let o_med = oracle["median"].as_array().unwrap();

    let mut max_rel = 0.0_f64;
    let mut bit_ok = true;
    for i in 0..p_mean.cells.len() {
        let om = o_mean[i].as_f64().unwrap();
        let rel = (p_mean.cells[i] - om).abs() / om.abs().max(1e-12);
        if rel > max_rel {
            max_rel = rel;
        }
        if (p_max.cells[i] - o_max[i].as_f64().unwrap()).abs() > 1e-12
            || (p_med.cells[i] - o_med[i].as_f64().unwrap()).abs() > 1e-12
        {
            bit_ok = false;
        }
    }
    let p3a = p_mean.cells.len() == 12 && max_rel <= 1e-12 && bit_ok;
    println!(
        "  3a  mean/max/med over beta: cells {}, max rel diff {:.2e}   {}",
        p_mean.cells.len(),
        max_rel,
        if p3a { "PASS" } else { "FAIL" }
    );

    // 3b: counts and legend title
    let o_min = oracle["counts"]["min"].as_u64().unwrap() as u32;
    let o_med_c = oracle["counts"]["median"].as_f64().unwrap();
    let o_max_c = oracle["counts"]["max"].as_u64().unwrap() as u32;
    let expected_title = format!("mean of chi_sub over beta (n = {o_min}..{o_max_c})");
    let p3b = p_mean.summary.min == o_min
        && p_mean.summary.median == o_med_c
        && p_mean.summary.max == o_max_c
        && p_mean.legend_title == expected_title;
    println!(
        "  3b  counts {}/{}/{}, title \"{}\"   {}",
        p_mean.summary.min,
        p_mean.summary.median,
        p_mean.summary.max,
        p_mean.legend_title,
        if p3b { "PASS" } else { "FAIL" }
    );

    // 3c: held-and-reduced refusal E_PROJECT_AXIS_HELD exit 5
    let err_held = project(
        &ds_a,
        &ProjectArgs {
            holds: vec![Hold {
                axis: 0,
                value: 1.0,
                tolerance: 0.0,
            }],
            reduce: ReduceSpec {
                axis: 0,
                operator: Operator::Mean,
                q: None,
            },
            show: vec![1, 2],
            dedupe: Dedupe::None,
            uncertainty: none_unc,
            support_threshold: 1,
        },
    )
    .unwrap_err();
    let p3c = err_held.code == ErrorCode::EProjectAxisHeld && err_held.exit_code() == 5;
    println!(
        "  3c  held-and-reduced {} exit {}                  {}",
        err_held.code.as_str(),
        err_held.exit_code(),
        if p3c { "PASS" } else { "FAIL" }
    );

    // 3d: Monte Carlo vs Linear vs Oracle
    let lin = run_op(
        Operator::Mean,
        None,
        UncArgs {
            method: Method::Linear,
            draws: 1000,
            seed: 12345,
            interval: (5.0, 95.0),
        },
    )
    .unwrap();
    let mc = run_op(
        Operator::Mean,
        None,
        UncArgs {
            method: Method::MonteCarlo,
            draws: 1000,
            seed: 12345,
            interval: (5.0, 95.0),
        },
    )
    .unwrap();
    let hw_lin = lin.intervals[0].unwrap().half_width;
    let hw_mc = mc.intervals[0].unwrap().half_width;
    let rel_hw = (hw_mc - hw_lin).abs() / hw_lin;
    let o_hw = oracle["cell0_mc"]["half_width"].as_f64().unwrap();
    let oracle_diff = (hw_mc - o_hw).abs();
    // Closed-form check: cell 0 has 40 samples (20 base + 20 duplicates) with uniform chi_err = 0.25 / sqrt(200)
    let closed_form_sig = (0.25 / 200.0_f64.sqrt()) / 40.0_f64.sqrt();
    let closed_form_hw = 1.6448536269514722 * closed_form_sig;
    let lin_closed_diff = (hw_lin - closed_form_hw).abs();
    let mc_closed_rel = (hw_mc - closed_form_hw).abs() / closed_form_hw;
    let mc_tol = 1.5811388300841898 / (1000.0_f64).sqrt(); // 0.05 at 1000 draws, scales as 1/sqrt(n)
    let p3d = rel_hw <= mc_tol
        && oracle_diff <= 1e-12
        && lin_closed_diff <= 1e-12
        && mc_closed_rel <= mc_tol;
    println!(
        "  3d  hw mc {:.4} lin {:.4} closed {:.4} (lin diff {:.2e}, oracle diff {:.2e}) {}",
        hw_mc,
        hw_lin,
        closed_form_hw,
        lin_closed_diff,
        oracle_diff,
        if p3d { "PASS" } else { "FAIL" }
    );

    // 3e: same seed bit-identical, different seed differs
    let mc2 = run_op(
        Operator::Mean,
        None,
        UncArgs {
            method: Method::MonteCarlo,
            draws: 1000,
            seed: 12345,
            interval: (5.0, 95.0),
        },
    )
    .unwrap();
    let mc_diff = run_op(
        Operator::Mean,
        None,
        UncArgs {
            method: Method::MonteCarlo,
            draws: 1000,
            seed: 99999,
            interval: (5.0, 95.0),
        },
    )
    .unwrap();
    let p3e = mc.intervals[0] == mc2.intervals[0] && mc.intervals[0] != mc_diff.intervals[0];
    println!(
        "  3e  same-seed identical {}, diff-seed differs {}            {}",
        mc.intervals[0] == mc2.intervals[0],
        mc.intervals[0] != mc_diff.intervals[0],
        if p3e { "PASS" } else { "FAIL" }
    );

    let all_ok = p3a && p3b && p3c && p3d && p3e;
    println!("GATE 3: {}", if all_ok { "PASS (5/5)" } else { "FAIL" });
    if all_ok { 0 } else { 1 }
}
