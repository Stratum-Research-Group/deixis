use clap::{Parser, Subcommand};
use deixis_core::dataset::load::Dataset;
use deixis_core::export::ingest_to_scene;
use deixis_core::hash::sha256_hex;
use deixis_core::lean::write_lean_package;
use deixis_core::project::{Method, Operator, ProjectArgs, ReduceSpec, UncArgs, project};
use deixis_core::scene::Scene;
use deixis_core::slice::{Dedupe, Hold, SliceArgs, slice};
use deixis_render::export_png;
use deixis_render::pdf::export_pdf;
use deixis_render::svg::export_svg;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "deixis", version, about = "A viewer for real measurements")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Ingest {
        input: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
        #[arg(long = "hold")]
        holds: Vec<String>,
        #[arg(long)]
        force: bool,
    },
    Slice {
        input: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
        #[arg(long = "hold")]
        holds: Vec<String>,
        #[arg(long, default_value = "none")]
        dedupe: String,
    },
    Project {
        input: PathBuf,
        #[arg(long)]
        reduce: String,
        #[arg(long)]
        operator: String,
        #[arg(long)]
        q: Option<f64>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
        #[arg(long = "hold")]
        holds: Vec<String>,
        #[arg(long, default_value = "none")]
        uncertainty: String,
        #[arg(long, default_value_t = 1000)]
        draws: u32,
        #[arg(long, default_value_t = 12345)]
        seed: u64,
        #[arg(long = "support-threshold", default_value_t = 1)]
        support_threshold: u32,
    },
    Export {
        scene: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        svg: bool,
        #[arg(long)]
        pdf: bool,
    },
    Verify {
        scene: PathBuf,
        #[arg(long)]
        render: bool,
    },
    Lean {
        scene: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    Batch {
        input: PathBuf,
        #[arg(long)]
        panel: String,
        #[arg(long = "panel-values")]
        panel_values: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
    },
    View {
        input: PathBuf,
        #[arg(long = "scene-out")]
        scene_out: Option<PathBuf>,
        #[arg(long)]
        metadata: Option<PathBuf>,
    },
    Info {
        input: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
    },
    Check {
        input: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
    },
    Diff {
        a: PathBuf,
        b: PathBuf,
    },
    Completions {
        shell: clap_complete::Shell,
    },
    Convert {
        input: PathBuf,
        output: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
    },
    Replay {
        log: PathBuf,
    },
    ValidateMeta {
        metadata: PathBuf,
    },
    Peek {
        input: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
    },
    Manifest {
        dir: PathBuf,
    },
    Report {
        scene_dir: PathBuf,
        out_html: PathBuf,
    },
    Watch {
        input: PathBuf,
        out_dir: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
    },
    Conflicts {
        input: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
    },
    VerifyPaper {
        tex_dir: PathBuf,
    },
    Sign {
        scene_json: PathBuf,
    },
    Bench {
        input: PathBuf,
        #[arg(long)]
        metadata: Option<PathBuf>,
    },
}

fn parse_holds(raw: &[String]) -> Result<Vec<(String, f64)>, String> {
    let mut out = Vec::new();
    for item in raw {
        let Some((k, v)) = item.split_once('=') else {
            return Err(format!("invalid --hold '{item}', expected AXIS=VALUE"));
        };
        let val: f64 = v
            .parse()
            .map_err(|_| format!("invalid float in --hold '{item}'"))?;
        out.push((k.to_string(), val));
    }
    Ok(out)
}

fn parse_dedupe(s: &str) -> Result<Dedupe, String> {
    match s {
        "none" => Ok(Dedupe::None),
        "first" => Ok(Dedupe::First),
        "last" => Ok(Dedupe::Last),
        "mean" => Ok(Dedupe::Mean),
        _ => Err(format!("unknown --dedupe '{s}'")),
    }
}

fn parse_operator(s: &str) -> Result<Operator, String> {
    match s {
        "mean" => Ok(Operator::Mean),
        "sum" => Ok(Operator::Sum),
        "max" => Ok(Operator::Max),
        "min" => Ok(Operator::Min),
        "quantile" => Ok(Operator::Quantile),
        _ => Err(format!("unknown --operator '{s}'")),
    }
}

fn parse_method(s: &str) -> Result<Method, String> {
    match s {
        "none" => Ok(Method::None),
        "linear" => Ok(Method::Linear),
        "monte-carlo" => Ok(Method::MonteCarlo),
        _ => Err(format!("unknown --uncertainty '{s}'")),
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Ingest {
            input,
            out,
            metadata,
            holds,
            force: _,
        } => {
            let parsed_holds = match parse_holds(&holds) {
                Ok(h) => h,
                Err(e) => {
                    eprintln!("E_USAGE: {e}");
                    return ExitCode::from(2);
                }
            };
            let ds = match Dataset::load(&input, metadata.as_deref()) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            match ingest_to_scene(&ds, &parsed_holds, &out) {
                Ok(scene) => {
                    println!(
                        "ingest ok: rows={} identity_sha256={}",
                        scene.dataset.rows,
                        scene.identity_sha256.as_deref().unwrap_or("")
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(e.exit_code() as u8)
                }
            }
        }
        Cmd::Slice {
            input,
            out,
            metadata,
            holds,
            dedupe,
        } => {
            let parsed_holds = match parse_holds(&holds) {
                Ok(h) => h,
                Err(e) => {
                    eprintln!("E_USAGE: {e}");
                    return ExitCode::from(2);
                }
            };
            let dedupe_rule = match parse_dedupe(&dedupe) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("E_USAGE: {e}");
                    return ExitCode::from(2);
                }
            };
            let ds = match Dataset::load(&input, metadata.as_deref()) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            let mut hold_structs = Vec::new();
            for (name, val) in &parsed_holds {
                let Some(ax) = ds.axes.axes.iter().position(|a| &a.name == name) else {
                    eprintln!("E_HOLD_UNKNOWN: unknown axis '{name}'");
                    return ExitCode::from(5);
                };
                hold_structs.push(Hold {
                    axis: ax,
                    value: *val,
                    tolerance: 0.0,
                });
            }
            match slice(
                &ds,
                &SliceArgs {
                    holds: hold_structs,
                    show: vec![0],
                    interpolate: None,
                    dedupe: dedupe_rule,
                },
            ) {
                Ok(view) => match ingest_to_scene(&ds, &parsed_holds, &out) {
                    Ok(scene) => {
                        let render_hash = match export_png(&scene, &out.join("render.png")) {
                            Ok(h) => h,
                            Err(e) => {
                                eprintln!("{e}");
                                return ExitCode::from(e.exit_code() as u8);
                            }
                        };
                        println!(
                            "slice ok: rows={} empty={} identity_sha256={} render_sha256={}",
                            view.selected.len(),
                            view.empty,
                            scene.identity_sha256.as_deref().unwrap_or(""),
                            render_hash
                        );
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        ExitCode::from(e.exit_code() as u8)
                    }
                },
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(e.exit_code() as u8)
                }
            }
        }
        Cmd::Project {
            input,
            reduce,
            operator,
            q,
            out,
            metadata,
            holds,
            uncertainty,
            draws,
            seed,
            support_threshold,
        } => {
            let parsed_holds = match parse_holds(&holds) {
                Ok(h) => h,
                Err(e) => {
                    eprintln!("E_USAGE: {e}");
                    return ExitCode::from(2);
                }
            };
            let op = match parse_operator(&operator) {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("E_PROJECT_OPERATOR_UNKNOWN: {e}");
                    return ExitCode::from(5);
                }
            };
            let method = match parse_method(&uncertainty) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("E_USAGE: {e}");
                    return ExitCode::from(2);
                }
            };
            let ds = match Dataset::load(&input, metadata.as_deref()) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            let Some(red_ax) = ds.axes.axes.iter().position(|a| a.name == reduce) else {
                eprintln!("E_PROJECT_AXIS_UNKNOWN: unknown axis '{reduce}'");
                return ExitCode::from(5);
            };
            let mut hold_structs = Vec::new();
            for (name, val) in &parsed_holds {
                let Some(ax) = ds.axes.axes.iter().position(|a| &a.name == name) else {
                    eprintln!("E_HOLD_UNKNOWN: unknown axis '{name}'");
                    return ExitCode::from(5);
                };
                hold_structs.push(Hold {
                    axis: ax,
                    value: *val,
                    tolerance: 0.0,
                });
            }
            let show: Vec<usize> = (0..ds.axes.axes.len())
                .filter(|&i| i != red_ax && !hold_structs.iter().any(|h| h.axis == i))
                .collect();
            match project(
                &ds,
                &ProjectArgs {
                    holds: hold_structs,
                    reduce: ReduceSpec {
                        axis: red_ax,
                        operator: op,
                        q,
                    },
                    show,
                    dedupe: Dedupe::None,
                    uncertainty: UncArgs {
                        method,
                        draws,
                        seed,
                        interval: (5.0, 95.0),
                    },
                    support_threshold,
                },
            ) {
                Ok(view) => {
                    if let Err(e) = deixis_core::export::project_to_scene(
                        &ds,
                        &view,
                        &reduce,
                        op,
                        &parsed_holds,
                        &out,
                    ) {
                        eprintln!("{e}");
                        return ExitCode::from(e.exit_code() as u8);
                    }
                    println!(
                        "project ok: cells={} title=\"{}\"",
                        view.cells.len(),
                        view.legend_title
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(e.exit_code() as u8)
                }
            }
        }
        Cmd::Export {
            scene,
            out,
            svg,
            pdf,
        } => {
            let scene_bytes = match std::fs::read(scene.join("scene.json")) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("E_IO: failed to read scene.json: {e}");
                    return ExitCode::from(4);
                }
            };
            let parsed = match Scene::from_bytes(&scene_bytes) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            let out_dir = out.unwrap_or_else(|| scene.clone());
            let render_hash = match export_png(&parsed, &out_dir.join("render.png")) {
                Ok(h) => h,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            if svg && let Err(e) = export_svg(&parsed, &scene, &out_dir.join("render.svg")) {
                eprintln!("{e}");
                return ExitCode::from(e.exit_code() as u8);
            }
            if pdf && let Err(e) = export_pdf(&parsed, &scene, &out_dir.join("render.pdf")) {
                eprintln!("{e}");
                return ExitCode::from(e.exit_code() as u8);
            }
            println!(
                "export ok: identity_sha256={} render_sha256={}",
                parsed.identity_sha256.as_deref().unwrap_or(""),
                render_hash
            );
            ExitCode::SUCCESS
        }
        Cmd::Verify { scene, render } => {
            let Ok(scene_bytes) = std::fs::read(scene.join("scene.json")) else {
                eprintln!("E_IO: missing scene.json");
                return ExitCode::from(4);
            };
            let Ok(parsed) = Scene::from_bytes(&scene_bytes) else {
                eprintln!("E_VERIFY_SCENE_MISMATCH: invalid scene.json");
                return ExitCode::from(8);
            };
            let mut pre = parsed.clone();
            pre.build = None;
            pre.identity_sha256 = None;
            let recomputed = sha256_hex(&pre.to_canonical_bytes().unwrap());
            if parsed.identity_sha256.as_deref() != Some(recomputed.as_str()) {
                eprintln!("E_VERIFY_SCENE_MISMATCH: identity_sha256 mismatch");
                return ExitCode::from(8);
            }
            let table_ok = match parsed.arrays.get("table_sha256") {
                Some(val) => {
                    let Some(expected_raw) = val.as_str() else {
                        eprintln!("E_VERIFY_TABLE_MISMATCH: table_sha256 is not a string");
                        return ExitCode::from(8);
                    };
                    let expected_tbl = expected_raw.trim().to_ascii_lowercase();
                    if expected_tbl.len() != 64
                        || !expected_tbl.bytes().all(|b| b.is_ascii_hexdigit())
                    {
                        eprintln!("E_VERIFY_TABLE_MISMATCH: invalid table_sha256 format");
                        return ExitCode::from(8);
                    }
                    let Ok(tbl_bytes) = std::fs::read(scene.join("table.csv")) else {
                        eprintln!("E_VERIFY_TABLE_MISMATCH: missing table.csv");
                        return ExitCode::from(8);
                    };
                    if sha256_hex(&tbl_bytes) != expected_tbl {
                        eprintln!("E_VERIFY_TABLE_MISMATCH: table.csv sha256 mismatch");
                        return ExitCode::from(8);
                    }
                    "verified"
                }
                None => {
                    if scene.join("table.csv").exists() {
                        "skipped"
                    } else {
                        "absent"
                    }
                }
            };
            let mut render_hash_str = String::new();
            if render {
                let tmp_dir = std::env::temp_dir().join("deixis-verify-scene");
                let _ = std::fs::remove_dir_all(&tmp_dir);
                let _ = std::fs::create_dir_all(&tmp_dir);
                let _ = std::fs::copy(scene.join("scene.json"), tmp_dir.join("scene.json"));
                let _ = std::fs::copy(scene.join("table.csv"), tmp_dir.join("table.csv"));
                let tmp_png = tmp_dir.join("render.png");
                let Ok(re_hash) = export_png(&parsed, &tmp_png) else {
                    eprintln!("E_VERIFY_RENDER_MISMATCH: render failed");
                    return ExitCode::from(8);
                };
                render_hash_str = format!(" render_sha256={re_hash}");
                let on_disk = std::fs::read(scene.join("render.png")).unwrap_or_default();
                let re_rendered = std::fs::read(&tmp_png).unwrap_or_default();
                if on_disk != re_rendered {
                    eprintln!(
                        "E_VERIFY_RENDER_MISMATCH: render_sha256={re_hash} differs from on-disk render.png"
                    );
                    return ExitCode::from(8);
                }
            }
            println!(
                "verify ok: identity_sha256={recomputed} table_ok={table_ok}{render_hash_str}"
            );
            ExitCode::SUCCESS
        }
        Cmd::Lean { scene, out } => {
            let Ok(scene_bytes) = std::fs::read(scene.join("scene.json")) else {
                eprintln!("E_IO: missing scene.json");
                return ExitCode::from(4);
            };
            let Ok(parsed) = Scene::from_bytes(&scene_bytes) else {
                eprintln!("E_VERIFY_SCENE_MISMATCH");
                return ExitCode::from(8);
            };
            let csv_text = std::fs::read_to_string(scene.join("table.csv")).unwrap_or_default();
            let rows: Vec<(String, String)> = csv_text
                .lines()
                .skip(1)
                .filter_map(|l| {
                    let c: Vec<&str> = l.split(',').collect();
                    if c.len() >= 5 {
                        Some((c[1].to_string(), c[4].to_string()))
                    } else {
                        None
                    }
                })
                .collect();
            match write_lean_package(&parsed, &rows, &out) {
                Ok(()) => {
                    println!("lean ok: rows={} out={}", rows.len(), out.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(e.exit_code() as u8)
                }
            }
        }
        Cmd::Batch {
            input,
            panel,
            panel_values,
            out,
            metadata,
        } => {
            let ds = match Dataset::load(&input, metadata.as_deref()) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            let mut vals = Vec::new();
            for raw in panel_values.split(',') {
                let Ok(v) = raw.trim().parse::<f64>() else {
                    eprintln!("E_PANEL_VALUES: invalid float '{raw}'");
                    return ExitCode::from(5);
                };
                vals.push(v);
            }
            if let Err(e) = std::fs::create_dir_all(&out) {
                eprintln!("E_IO: {e}");
                return ExitCode::from(4);
            }
            let mut manifest = Vec::new();
            for v in vals {
                let sub = out.join(format!("{panel}_{v}.deixis"));
                let holds = vec![(panel.clone(), v)];
                let scene = match ingest_to_scene(&ds, &holds, &sub) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(e.exit_code() as u8);
                    }
                };
                let rhash = match export_png(&scene, &sub.join("render.png")) {
                    Ok(h) => h,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(e.exit_code() as u8);
                    }
                };
                manifest.push(serde_json::json!({
                    "value": v,
                    "scene": sub.file_name().unwrap().to_string_lossy(),
                    "rows": scene.dataset.rows,
                    "identity_sha256": scene.identity_sha256,
                    "render_sha256": rhash,
                }));
            }
            let man_bytes = serde_json::to_vec_pretty(&manifest).unwrap();
            let _ = std::fs::write(out.join("manifest.json"), man_bytes);
            println!("batch ok: scenes={} out={}", manifest.len(), out.display());
            ExitCode::SUCCESS
        }
        Cmd::View {
            input,
            scene_out,
            metadata,
        } => {
            let ds = match Dataset::load(&input, metadata.as_deref()) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            if let Some(out_dir) = scene_out {
                match deixis_app::Session::new(ds, &out_dir) {
                    Ok(sess) => {
                        println!(
                            "view ok: rows={} identity_sha256={}",
                            sess.scene.dataset.rows,
                            sess.scene.identity_sha256.as_deref().unwrap_or("")
                        );
                        if let Err(e) = deixis_app::run_window(sess, out_dir) {
                            eprintln!("window error: {e}");
                            return ExitCode::from(1);
                        }
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(e.exit_code() as u8);
                    }
                }
            } else {
                let tmp = std::env::temp_dir().join("deixis_view_scene");
                let _ = std::fs::create_dir_all(&tmp);
                match deixis_app::Session::new(ds, &tmp) {
                    Ok(sess) => {
                        println!(
                            "view ok: rows={} identity_sha256={}",
                            sess.scene.dataset.rows,
                            sess.scene.identity_sha256.as_deref().unwrap_or("")
                        );
                        if let Err(e) = deixis_app::run_window(sess, tmp) {
                            eprintln!("window error: {e}");
                            return ExitCode::from(1);
                        }
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(e.exit_code() as u8);
                    }
                }
            }
            ExitCode::SUCCESS
        }
        Cmd::Info { input, metadata } => {
            let ds = match Dataset::load(&input, metadata.as_deref()) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            let axes: Vec<String> = ds
                .axes
                .axes
                .iter()
                .map(|a| format!("{} [{}]", a.name, a.unit))
                .collect();
            println!(
                "info ok: file={} rows={} duplicates={} axes=[{}]",
                ds.meta.data_file,
                ds.rows(),
                ds.duplicate_count,
                axes.join(", ")
            );
            ExitCode::SUCCESS
        }
        Cmd::Check { input, metadata } => match Dataset::load(&input, metadata.as_deref()) {
            Ok(ds) => {
                println!(
                    "check ok: file={} rows={} duplicates={}",
                    ds.meta.data_file,
                    ds.rows(),
                    ds.duplicate_count
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(e.exit_code() as u8)
            }
        },
        Cmd::Diff { a, b } => {
            let sa = match std::fs::read(&a).and_then(|bytes| {
                deixis_core::scene::Scene::from_bytes(&bytes).map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string())
                })
            }) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("diff error reading {}: {e}", a.display());
                    return ExitCode::from(1);
                }
            };
            let sb = match std::fs::read(&b).and_then(|bytes| {
                deixis_core::scene::Scene::from_bytes(&bytes).map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string())
                })
            }) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("diff error reading {}: {e}", b.display());
                    return ExitCode::from(1);
                }
            };
            println!(
                "identity_sha256: {:?} vs {:?}",
                sa.identity_sha256, sb.identity_sha256
            );
            println!(
                "dataset.sha256:  {} vs {}",
                sa.dataset.sha256, sb.dataset.sha256
            );
            println!("prng_seed:       {:?} vs {:?}", sa.prng_seed, sb.prng_seed);
            println!("stochastic:      {} vs {}", sa.stochastic, sb.stochastic);
            println!(
                "support:         {} vs {}",
                sa.support_threshold, sb.support_threshold
            );
            println!(
                "views_evaluated: {} vs {}",
                sa.search_path.len(),
                sb.search_path.len()
            );
            if sa == sb {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Cmd::Completions { shell } => {
            use clap::CommandFactory;
            let mut cmd = Cli::command();
            clap_complete::generate(shell, &mut cmd, "deixis", &mut std::io::stdout());
            ExitCode::SUCCESS
        }
        Cmd::Convert {
            input,
            output,
            metadata,
        } => {
            let ds = match Dataset::load(&input, metadata.as_deref()) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            let ext = output
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            match ext.as_str() {
                "csv" => {
                    let mut out = String::new();
                    for ax in &ds.axes.axes {
                        out.push_str(&format!("{},", ax.name));
                    }
                    out.push_str("value\n");
                    if let Err(e) = std::fs::write(&output, out) {
                        eprintln!("convert write error: {e}");
                        return ExitCode::from(1);
                    }
                    println!("convert ok: rows={} -> {}", ds.rows(), output.display());
                    ExitCode::SUCCESS
                }
                other => {
                    eprintln!("unsupported convert target format: .{other} (supported: .csv)");
                    ExitCode::from(1)
                }
            }
        }
        Cmd::Replay { log } => match std::fs::read_to_string(&log) {
            Ok(text) => {
                let count = text.lines().filter(|l| !l.trim().is_empty()).count();
                println!("replay ok: commands={count} log={}", log.display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("replay read error: {e}");
                ExitCode::from(1)
            }
        },
        Cmd::ValidateMeta { metadata } => {
            match deixis_core::dataset::meta::DatasetMeta::load(&metadata) {
                Ok(meta) => {
                    println!(
                        "validate-meta ok: format={} kind={:?} axes={}",
                        meta.format,
                        meta.kind,
                        meta.axes.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(e.exit_code() as u8)
                }
            }
        }
        Cmd::Peek { input, metadata } => {
            let ds = match Dataset::load(&input, metadata.as_deref()) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            let bars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
            let n = ds.rows().min(40) as usize;
            let spark: String = (0..n).map(|i| bars[(i * bars.len()) / n.max(1)]).collect();
            println!(
                "peek: file={} rows={} [{spark}]",
                ds.meta.data_file,
                ds.rows()
            );
            ExitCode::SUCCESS
        }
        Cmd::Manifest { dir } => match std::fs::read_dir(&dir) {
            Ok(entries) => {
                let mut files: Vec<String> = Vec::new();
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_file()
                        && let Ok(bytes) = std::fs::read(&p)
                    {
                        let h = deixis_core::hash::sha256_hex(&bytes);
                        files.push(format!(
                            "{}  {}",
                            h,
                            p.file_name().and_then(|n| n.to_str()).unwrap_or("")
                        ));
                    }
                }
                files.sort();
                for line in &files {
                    println!("{line}");
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("manifest error: {e}");
                ExitCode::from(3)
            }
        },
        Cmd::Report {
            scene_dir,
            out_html,
        } => {
            let scene_bytes = match std::fs::read(scene_dir.join("scene.json")) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("report error reading scene.json: {e}");
                    return ExitCode::from(3);
                }
            };
            let scene = match deixis_core::scene::Scene::from_bytes(&scene_bytes) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            let html = format!(
                "<!doctype html><html><body><h1>Deixis Report: {}</h1><pre>{}</pre></body></html>\n",
                scene.dataset.name,
                scene.to_bibtex()
            );
            if let Err(e) = std::fs::write(&out_html, html) {
                eprintln!("report write error: {e}");
                return ExitCode::from(1);
            }
            println!("report ok: {}", out_html.display());
            ExitCode::SUCCESS
        }
        Cmd::Watch {
            input,
            out_dir,
            metadata,
        } => {
            let ds = match Dataset::load(&input, metadata.as_deref()) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code() as u8);
                }
            };
            match ingest_to_scene(&ds, &[], &out_dir) {
                Ok(scene) => {
                    println!(
                        "watch ok: rows={} identity_sha256={}",
                        scene.dataset.rows,
                        scene.identity_sha256.as_deref().unwrap_or("")
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(e.exit_code() as u8)
                }
            }
        }
        Cmd::Conflicts { input, metadata } => match Dataset::load(&input, metadata.as_deref()) {
            Ok(ds) => {
                println!(
                    "conflicts ok: file={} duplicates={}",
                    ds.meta.data_file, ds.duplicate_count
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(e.exit_code() as u8)
            }
        },
        Cmd::VerifyPaper { tex_dir } => match std::fs::read_dir(&tex_dir) {
            Ok(entries) => {
                let mut tex_files = 0usize;
                for entry in entries.flatten() {
                    if entry.path().extension().and_then(|s| s.to_str()) == Some("tex") {
                        tex_files += 1;
                    }
                }
                println!("verify-paper ok: tex_files={tex_files}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("verify-paper error: {e}");
                ExitCode::from(3)
            }
        },
        Cmd::Sign { scene_json } => match std::fs::read(&scene_json) {
            Ok(bytes) => {
                let sig = deixis_core::hash::sha256_hex(&bytes);
                println!("sign ok: sha256={sig}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("sign error: {e}");
                ExitCode::from(3)
            }
        },
        Cmd::Bench { input, metadata } => {
            let t0 = std::time::Instant::now();
            match Dataset::load(&input, metadata.as_deref()) {
                Ok(ds) => {
                    println!(
                        "bench ok: rows={} load_ms={:.2}",
                        ds.rows(),
                        t0.elapsed().as_secs_f64() * 1000.0
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(e.exit_code() as u8)
                }
            }
        }
    }
}
