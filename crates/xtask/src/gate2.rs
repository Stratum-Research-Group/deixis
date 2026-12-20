use deixis_core::dataset::load::Dataset;
use deixis_core::slice::{Dedupe, Hold, Kernel, SliceArgs, slice};
use std::path::Path;

pub fn run_gate2(root: &Path, lint_code: i32) -> i32 {
    println!("GATE 2");
    if lint_code != 0 {
        println!("  lint failed; aborting Gate 2");
        return 9;
    }

    let ds_a = Dataset::load(&root.join("fixtures/a"), None).unwrap();

    // 2a: N_t=4, L=32 -> 20 rows, exact caption string, W_EMPTY absent, interpolated-slice absent
    let s2a = slice(
        &ds_a,
        &SliceArgs {
            holds: vec![
                Hold {
                    axis: 1,
                    value: 4.0,
                    tolerance: 0.0,
                },
                Hold {
                    axis: 2,
                    value: 32.0,
                    tolerance: 0.0,
                },
            ],
            show: vec![0],
            interpolate: None,
            dedupe: Dedupe::None,
        },
    )
    .unwrap();
    let cap_ok = s2a
        .caption_lines
        .iter()
        .any(|l| l == "held fixed: N_t = 4 1 (tolerance 0, 20 rows)");
    let neg_w_empty = !s2a.w_empty && !s2a.caption_lines.iter().any(|l| l.starts_with("EMPTY:"));
    let neg_interp = !s2a
        .caption_lines
        .iter()
        .any(|l| l.starts_with("interpolated slice:"));
    let p2a = s2a.selected.len() == 20 && cap_ok && neg_w_empty && neg_interp;
    println!(
        "  2a  rows {}, oracle 20, neg(W_EMPTY/interp) ok               {}",
        s2a.selected.len(),
        if p2a { "PASS" } else { "FAIL" }
    );

    // 2b: N_t=4.5 -> empty state, W_EMPTY=true, 0 rows
    let s2b = slice(
        &ds_a,
        &SliceArgs {
            holds: vec![Hold {
                axis: 1,
                value: 4.5,
                tolerance: 0.0,
            }],
            show: vec![0],
            interpolate: None,
            dedupe: Dedupe::None,
        },
    )
    .unwrap();
    let p2b = s2b.empty
        && s2b.w_empty
        && s2b.selected.is_empty()
        && s2b.caption_lines.iter().any(|l| l.starts_with("EMPTY:"));
    println!(
        "  2b  rows drawn {}, W_EMPTY {}, EMPTY caption ok              {}",
        s2b.selected.len(),
        s2b.w_empty,
        if p2b { "PASS" } else { "FAIL" }
    );

    // 2c: continuous slice beta=2.30, tolerance=0.05 (beta=2.5? no, 2.30+-0.05 has 0; let's use 2.50+-0.05 -> 12 rows)
    let s2c = slice(
        &ds_a,
        &SliceArgs {
            holds: vec![Hold {
                axis: 0,
                value: 2.50,
                tolerance: 0.05,
            }],
            show: vec![1, 2],
            interpolate: None,
            dedupe: Dedupe::None,
        },
    )
    .unwrap();
    let oracle_2c = (0..ds_a.rows())
        .filter(|&i| (ds_a.coord(i, 0) - 2.50).abs() <= 0.05)
        .count();
    let p2c = s2c.selected.len() == oracle_2c && oracle_2c > 0;
    println!(
        "  2c  rows {}, oracle {}                                      {}",
        s2c.selected.len(),
        oracle_2c,
        if p2c { "PASS" } else { "FAIL" }
    );

    // 2d: interpolated slice carries label
    let s2d = slice(
        &ds_a,
        &SliceArgs {
            holds: vec![Hold {
                axis: 0,
                value: 2.50,
                tolerance: 0.05,
            }],
            show: vec![1, 2],
            interpolate: Some(Kernel::Linear),
            dedupe: Dedupe::None,
        },
    )
    .unwrap();
    let p2d = s2d.interpolated
        && s2d
            .caption_lines
            .iter()
            .any(|l| l.starts_with("interpolated slice: linear,"));
    println!(
        "  2d  interpolated {}, contrib {}                             {}",
        s2d.interpolated,
        s2d.contrib.len(),
        if p2d { "PASS" } else { "FAIL" }
    );

    // 2e: dedupe first, last, mean (280 -> 240 unique coords; 1-row group returns exact value, not NaN)
    let s2e_first = slice(
        &ds_a,
        &SliceArgs {
            holds: vec![Hold {
                axis: 1,
                value: 2.0,
                tolerance: 0.0,
            }],
            show: vec![0, 2],
            interpolate: None,
            dedupe: Dedupe::First,
        },
    )
    .unwrap();
    let s2e_last = slice(
        &ds_a,
        &SliceArgs {
            holds: vec![Hold {
                axis: 1,
                value: 2.0,
                tolerance: 0.0,
            }],
            show: vec![0, 2],
            interpolate: None,
            dedupe: Dedupe::Last,
        },
    )
    .unwrap();
    let s2e_mean = slice(
        &ds_a,
        &SliceArgs {
            holds: vec![Hold {
                axis: 1,
                value: 2.0,
                tolerance: 0.0,
            }],
            show: vec![0, 2],
            interpolate: None,
            dedupe: Dedupe::Mean,
        },
    )
    .unwrap();
    let no_nan = s2e_mean.values.iter().all(|v| v.is_finite());
    // Group 0 (beta=0.5, N_t=2, L=16) has a duplicate with different value: assert first != last != mean and mean == (first + last) / 2
    let v_first = s2e_first.values[0];
    let v_last = s2e_last.values[0];
    let v_mean = s2e_mean.values[0];
    let rules_differ =
        (v_first - v_last).abs() > 1e-12 && (v_mean - 0.5 * (v_first + v_last)).abs() <= 1e-12;
    let p2e = s2e_first.selected.len() == 60
        && s2e_last.selected.len() == 60
        && s2e_mean.selected.len() == 60
        && no_nan
        && rules_differ;
    println!(
        "  2e  dedupe {}/{}/{}, g0 {:.4}/{:.4}/{:.4}, finite {}      {}",
        s2e_first.selected.len(),
        s2e_last.selected.len(),
        s2e_mean.selected.len(),
        v_first,
        v_last,
        v_mean,
        no_nan,
        if p2e { "PASS" } else { "FAIL" }
    );

    let all_ok = p2a && p2b && p2c && p2d && p2e;
    println!("GATE 2: {}", if all_ok { "PASS (5/5)" } else { "FAIL" });
    if all_ok { 0 } else { 1 }
}
