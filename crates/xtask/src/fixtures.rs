use deixis_core::hash::sha256_hex;
use deixis_core::normal::normal_from_u32;
use deixis_core::rng::Rng;
use std::fmt::Write as _;
use std::path::Path;

pub fn generate_fixture_a(root: &Path, check_only: bool) -> Result<(), String> {
    let dir = root.join("fixtures/a");
    if !check_only {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    }

    let betas: Vec<f64> = (1..=20).map(|k| 0.5 * k as f64).collect();
    let n_ts = [2.0_f64, 4.0, 8.0, 16.0];
    let ls = [16.0_f64, 32.0, 64.0];

    let mut base_rows = Vec::with_capacity(240);
    for (ib, &beta) in betas.iter().enumerate() {
        for (it, &n_t) in n_ts.iter().enumerate() {
            for (il, &l) in ls.iter().enumerate() {
                let i = (ib * 4 + it) * 3 + il;
                let mut rng = Rng::for_cell(20261220, i as u64);
                let z1 = normal_from_u32(rng.next_u32());
                let z2 = normal_from_u32(rng.next_u32());
                let n_configs = 100.0 * n_t;
                let chi_err = 0.25 / n_configs.sqrt();
                let g_beta = 2.0 + 0.75 * beta.sin();
                let chi_sub =
                    g_beta * (n_t / 4.0).powf(-0.5) * (32.0 / l).powf(0.25) + chi_err * z1;
                let xi = 0.5 * chi_sub + 0.1 * z2;
                let xi_err = 0.1_f64;
                let tau = 1.0 / (1.0 + beta);
                base_rows.push((
                    beta, n_t, l, chi_sub, chi_err, xi, xi_err, tau, n_configs, rng,
                ));
            }
        }
    }

    let mut csv_buf = String::from("beta,N_t,L,chi_sub,chi_err,xi,xi_err,tau,n_configs\n");
    for (beta, n_t, l, chi_sub, chi_err, xi, xi_err, tau, n_configs, _) in &base_rows {
        let _ = writeln!(
            csv_buf,
            "{beta},{n_t},{l},{chi_sub},{chi_err},{xi},{xi_err},{tau},{n_configs}"
        );
    }
    // 40 duplicate rows for i in 0, 6, 12, ... 234
    for i in (0..240).step_by(6) {
        let (beta, n_t, l, _, chi_err, _, xi_err, tau, n_configs, ref mut rng) = base_rows[i];
        let z3 = normal_from_u32(rng.next_u32());
        let z4 = normal_from_u32(rng.next_u32());
        let g_beta = 2.0 + 0.75 * beta.sin();
        let chi_sub = g_beta * (n_t / 4.0).powf(-0.5) * (32.0 / l).powf(0.25) + chi_err * z3;
        let xi = 0.5 * chi_sub + 0.1 * z4;
        let _ = writeln!(
            csv_buf,
            "{beta},{n_t},{l},{chi_sub},{chi_err},{xi},{xi_err},{tau},{n_configs}"
        );
    }

    let csv_bytes = csv_buf.as_bytes();
    let csv_hash = sha256_hex(csv_bytes);
    let meta = serde_json::json!({
        "format": "deixis.dataset/1",
        "kind": "table",
        "data_file": "data.csv",
        "sha256": csv_hash,
        "axes": [
            {"name": "beta", "unit": "1", "kind": "continuous", "column": "beta"},
            {"name": "N_t", "unit": "1", "kind": "discrete", "column": "N_t"},
            {"name": "L", "unit": "1", "kind": "discrete", "column": "L"}
        ],
        "channels": {
            "value": {"column": "chi_sub", "unit": "1", "description": "magnetic susceptibility"},
            "uncertainty": {"column": "chi_err", "unit": "1", "kind": "std", "independence": "independent"},
            "support": {"column": "n_configs", "unit": "1", "kind": "count"}
        },
        "duplicates": {"policy": "count"}
    });
    let meta_bytes = format!("{}\n", serde_json::to_string_pretty(&meta).unwrap()).into_bytes();

    let csv_path = dir.join("data.csv");
    let meta_path = dir.join("dataset.json");
    if check_only {
        let on_disk_csv = std::fs::read(&csv_path).map_err(|e| e.to_string())?;
        let on_disk_meta = std::fs::read(&meta_path).map_err(|e| e.to_string())?;
        if on_disk_csv != csv_bytes || on_disk_meta != meta_bytes {
            return Err("fixture A differs from generator".into());
        }
    } else {
        std::fs::write(&csv_path, csv_bytes).map_err(|e| e.to_string())?;
        std::fs::write(&meta_path, meta_bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}
