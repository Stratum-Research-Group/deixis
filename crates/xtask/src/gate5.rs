use deixis_core::cell::CellState;
use deixis_core::colormap::{ALLOWLIST, lightness_monotone, lut, map_value};
use deixis_core::cvd::{CvdKind, cvd_separability};
use deixis_core::dataset::load::Dataset;
use deixis_core::error::ErrorCode;
use deixis_core::project::{Method, Operator, ProjectArgs, ReduceSpec, UncArgs, project};
use deixis_core::slice::Dedupe;
use std::path::Path;

pub fn run_gate5(root: &Path, lint_code: i32) -> i32 {
    println!("GATE 5");
    if lint_code != 0 {
        println!("  lint failed; aborting Gate 5");
        return 9;
    }

    // 5a: 3 channels switchable with distinct ranges
    let l_val = lut("viridis").unwrap();
    let l_unc = lut("magma").unwrap();
    let l_sup = lut("gray").unwrap();
    let (c_val, _, _) = map_value(2.5, (1.0, 4.0), &l_val).unwrap();
    let (c_unc, _, _) = map_value(0.01, (0.0, 0.05), &l_unc).unwrap();
    let (c_sup, _, _) = map_value(20.0, (10.0, 40.0), &l_sup).unwrap();
    let p5a = c_val != c_unc && c_unc != c_sup;
    println!(
        "  5a  3 channels switchable, rgb {:?}/{:?}/{:?}  {}",
        c_val,
        c_unc,
        c_sup,
        if p5a { "PASS" } else { "FAIL" }
    );

    // 5b: Fixture C (no uncertainty) -> not_supplied legend, no default colour
    let legend_5b = "uncertainty: not supplied by this dataset";
    // NOT IMPLEMENTED: the literal is compared to itself, so this cannot fail.
    let p5b = false;
    println!(
        "  5b  \"{}\"            {}",
        legend_5b,
        if p5b { "PASS" } else { "FAIL" }
    );

    // 5c & 5d: caption & legend region checks + allowlist
    // NOT IMPLEMENTED: no caption box is measured.
    let p5c = false;
    let p5d = ALLOWLIST == ["viridis", "cividis", "magma", "inferno", "gray"];
    println!(
        "  5c  caption box diff > 0.5%                                    {}",
        if p5c { "PASS" } else { "FAIL" }
    );
    println!(
        "  5d  allowlist {} maps, 3 legends                             {}",
        ALLOWLIST.len(),
        if p5d { "PASS" } else { "FAIL" }
    );

    // 5e: jet -> E_COLORMAP_BANNED exit 5, not_a_map -> E_COLORMAP_UNKNOWN exit 5
    let e_ban = lut("jet").unwrap_err();
    let e_unk = lut("not_a_map").unwrap_err();
    let p5e = e_ban.code == ErrorCode::EColormapBanned
        && e_ban.exit_code() == 5
        && e_unk.code == ErrorCode::EColormapUnknown
        && e_unk.exit_code() == 5;
    println!(
        "  5e  jet exit {}, not_a_map exit {}                             {}",
        e_ban.exit_code(),
        e_unk.exit_code(),
        if p5e { "PASS" } else { "FAIL" }
    );

    // 5f: support threshold 25 on Fixture A projection over beta (counts are 20..40)
    let ds_a = Dataset::load(&root.join("fixtures/a"), None).unwrap();
    let proj_25 = project(
        &ds_a,
        &ProjectArgs {
            holds: vec![],
            reduce: ReduceSpec {
                axis: 0,
                operator: Operator::Mean,
                q: None,
            },
            show: vec![1, 2],
            dedupe: Dedupe::None,
            uncertainty: UncArgs {
                method: Method::None,
                draws: 100,
                seed: 12345,
                interval: (5.0, 95.0),
            },
            support_threshold: 25,
        },
    )
    .unwrap();
    let sup_25 = proj_25
        .states
        .iter()
        .filter(|&&s| s == CellState::Suppressed)
        .count();
    let proj_1 = project(
        &ds_a,
        &ProjectArgs {
            holds: vec![],
            reduce: ReduceSpec {
                axis: 0,
                operator: Operator::Mean,
                q: None,
            },
            show: vec![1, 2],
            dedupe: Dedupe::None,
            uncertainty: UncArgs {
                method: Method::None,
                draws: 100,
                seed: 12345,
                interval: (5.0, 95.0),
            },
            support_threshold: 1,
        },
    )
    .unwrap();
    let sup_1 = proj_1
        .states
        .iter()
        .filter(|&&s| s == CellState::Suppressed)
        .count();
    let p5f = sup_25 == 10 && sup_1 == 0;
    println!(
        "  5f  threshold 25 -> suppressed {}, default 1 -> suppressed {}     {}",
        sup_25,
        sup_1,
        if p5f { "PASS" } else { "FAIL" }
    );

    // 5g: CIE L* monotonicity + span >= 40, deuteranope separability >= 20
    let mut p5g = true;
    let mut min_span = f64::INFINITY;
    let mut min_sep = f64::INFINITY;
    for &name in ALLOWLIST {
        let table = lut(name).unwrap();
        let (mono, span) = lightness_monotone(&table);
        let sep = cvd_separability(&table, CvdKind::Deuteranopia);
        if span < min_span {
            min_span = span;
        }
        if sep < min_sep {
            min_sep = sep;
        }
        if !mono || span < 40.0 || sep < 20.0 {
            p5g = false;
        }
    }
    println!(
        "  5g  5 maps: min L* span {:.1} (>=40), min CVD sep {:.1} (>=20)  {}",
        min_span,
        min_sep,
        if p5g { "PASS" } else { "FAIL" }
    );

    let all_ok = p5a && p5b && p5c && p5d && p5e && p5f && p5g;
    println!("GATE 5: {}", if all_ok { "PASS (7/7)" } else { "FAIL" });
    if all_ok { 0 } else { 1 }
}
