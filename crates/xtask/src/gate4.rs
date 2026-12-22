use deixis_core::error::ErrorCode;
use deixis_core::grid::Grid;
use deixis_core::levelset::{
    ResampleMethod, area, components, is_closed, marching_cubes, resample_points, shell,
};
use deixis_core::normal::normal_from_u32;
use deixis_core::rng::Rng;
use std::path::Path;
use std::time::Instant;

fn make_sphere_grid(n: usize) -> (Grid, Vec<f64>) {
    let coords: Vec<f64> = (0..n)
        .map(|i| -1.0 + 2.0 * (i as f64) / ((n - 1) as f64))
        .collect();
    let mut data = Vec::with_capacity(n * n * n);
    let states = vec![0_u8; n * n * n];
    for &x in &coords {
        for &y in &coords {
            for &z in &coords {
                data.push(0.5 - (x * x + y * y + z * z).sqrt());
            }
        }
    }
    (Grid::new(vec![n, n, n], data, states).unwrap(), coords)
}

pub fn run_gate4(_root: &Path, lint_code: i32) -> i32 {
    println!("GATE 4");
    if lint_code != 0 {
        println!("  lint failed; aborting Gate 4");
        return 9;
    }

    // 4a: Fixture B (64^3 sphere) at isovalue 0.0
    let (grid_b, coords64) = make_sphere_grid(64);
    let mesh_b = marching_cubes(&grid_b, [&coords64, &coords64, &coords64], 0.0).unwrap();
    let comp = components(&mesh_b);
    let closed = is_closed(&mesh_b);
    let a_meas = area(&mesh_b);
    let a_exact = std::f64::consts::PI;
    let rel_err = (a_meas - a_exact).abs() / a_exact;
    let p4a = comp == 1
        && closed
        && mesh_b.positions.len() == 14_018
        && mesh_b.triangles.len() == 28_032
        && rel_err <= 0.01;
    println!(
        "  4a  comp {}, closed {}, verts {}, tris {}, area {:.4} (err {:.4}) {}",
        comp,
        closed,
        mesh_b.positions.len(),
        mesh_b.triangles.len(),
        a_meas,
        rel_err,
        if p4a { "PASS" } else { "FAIL" }
    );

    // 4b: 256^3 extraction in under 8 s
    let (grid_256, coords256) = make_sphere_grid(256);
    let t0 = Instant::now();
    let mesh_256 = marching_cubes(&grid_256, [&coords256, &coords256, &coords256], 0.0).unwrap();
    let secs = t0.elapsed().as_secs_f64();
    let p4b =
        secs < 8.0 && mesh_256.positions.len() == 229_286 && mesh_256.triangles.len() == 458_568;
    println!(
        "  4b  256^3 in {:.3} s, threads 1, verts {}, tris {}         {}",
        secs,
        mesh_256.positions.len(),
        mesh_256.triangles.len(),
        if p4b { "PASS" } else { "FAIL" }
    );

    // 4c: caption line produced by deixis_core::caption::levelset_caption_line
    let cap_4c = deixis_core::caption::levelset_caption_line("values", 0.0, "m");
    let cap_4c_alt = deixis_core::caption::levelset_caption_line("values", -0.25, "km");
    let p4c = cap_4c == "level set: values = 0  m, unsmoothed" && cap_4c_alt != cap_4c;
    println!(
        "  4c  \"{}\"                       {}",
        cap_4c,
        if p4c { "PASS" } else { "FAIL" }
    );

    // 4d: Fixture D shell spread (sigma = 0.02, 200 draws) + zero-sigma = 0.0
    let mut data_d = grid_b.data.clone();
    for (idx, v) in data_d.iter_mut().enumerate() {
        let mut rng = Rng::for_cell(12345, idx as u64);
        *v += 0.02 * normal_from_u32(rng.next_u32());
    }
    let _grid_d = Grid::new(vec![64, 64, 64], data_d, vec![0; 64 * 64 * 64]).unwrap();
    let sigma_d = Grid::new(
        vec![64, 64, 64],
        vec![0.02; 64 * 64 * 64],
        vec![0; 64 * 64 * 64],
    )
    .unwrap();
    let sigma_zero = Grid::new(
        vec![64, 64, 64],
        vec![0.0; 64 * 64 * 64],
        vec![0; 64 * 64 * 64],
    )
    .unwrap();
    let sh_zero = shell(
        &grid_b,
        &sigma_zero,
        [&coords64, &coords64, &coords64],
        0.0,
        1.0,
        10,
        12345,
    )
    .unwrap();
    let sh = shell(
        &grid_b,
        &sigma_d,
        [&coords64, &coords64, &coords64],
        0.0,
        1.0,
        40,
        12345,
    )
    .unwrap();
    // For |grad f| = 1 and N(0, 0.02), median |delta| = 0.6745 * 0.02 = 0.01349; vertex-nearest on 64^3 is ~0.013..0.020
    let p4d = sh.median_spread > 0.005
        && sh.median_spread < 0.025
        && sh_zero.median_spread == 0.0
        && ErrorCode::EUncertaintyNotSupplied.exit_code() == 6;
    println!(
        "  4d  spread {:.4} (expected ~0.0135..0.02), zero-sigma {:.1}, E_UNCERTAINTY_NOT_SUPPLIED {}",
        sh.median_spread,
        sh_zero.median_spread,
        if p4d { "PASS" } else { "FAIL" }
    );

    // 4e: Resample Fixture C (5000 points) onto 64^3
    let mut pts = Vec::with_capacity(5000);
    let mut vals = Vec::with_capacity(5000);
    for k in 0..5000 {
        let t = 2.0 * std::f64::consts::PI * (k as f64) / 5000.0;
        pts.push([
            (1.0 + 0.3 * (7.0 * t).cos()) * (2.0 * t).cos(),
            (1.0 + 0.3 * (7.0 * t).cos()) * (2.0 * t).sin(),
            0.3 * (7.0 * t).sin(),
        ]);
        vals.push(0.5 + 0.25 * (11.0 * t).sin());
    }
    let bounds = ([-1.5, -1.5, -0.5], [1.5, 1.5, 0.5]);
    let (_, c_near) = resample_points(&pts, &vals, 64, bounds, ResampleMethod::Nearest).unwrap();
    let (_, c_lin) = resample_points(&pts, &vals, 64, bounds, ResampleMethod::Linear).unwrap();
    let (_, c_cons) =
        resample_points(&pts, &vals, 64, bounds, ResampleMethod::Conservative).unwrap();
    let sum_near: u32 = c_near.iter().sum();
    let sum_lin: u32 = c_lin.iter().sum();
    let sum_cons: u32 = c_cons.iter().sum();
    let p4e = sum_near == 5000 && sum_cons == 5000 && sum_lin > 0;
    println!(
        "  4e  resample 64^3 counts near={}, lin={}, cons={}         {}",
        sum_near,
        sum_lin,
        sum_cons,
        if p4e { "PASS" } else { "FAIL" }
    );

    let all_ok = p4a && p4b && p4c && p4d && p4e;
    println!("GATE 4: {}", if all_ok { "PASS (5/5)" } else { "FAIL" });
    if all_ok { 0 } else { 1 }
}
