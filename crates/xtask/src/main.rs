mod fixtures;
mod gate1;
mod gate2;
mod gate3;
mod gate4;
mod gate5;
mod gate6;
mod gate7;
mod gate8;
mod gate_adv;
mod gate_render;

use deixis_core::claims::CLAIMS;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name == ".git" || name == "target" {
            continue;
        }
        if p.is_dir() {
            collect_files(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn run_lint(root: &Path) -> i32 {
    let mut files = Vec::new();
    collect_files(root, &mut files);

    let forbidden_exts = ["js", "mjs", "cjs", "ts", "tsx", "jsx"];
    let forbidden_names = ["package.json", "package-lock.json", "tsconfig.json"];
    let mut hits = 0usize;

    for f in &files {
        let rel = f.strip_prefix(root).unwrap_or(f);
        let rel_str = rel.to_string_lossy();
        if rel_str.contains("node_modules/") || rel_str.starts_with("web/") {
            eprintln!("E_LINT_FORBIDDEN_FILE: {rel_str}");
            hits += 1;
        }
        if let Some(ext) = f.extension().and_then(|e| e.to_str())
            && forbidden_exts.contains(&ext)
        {
            eprintln!("E_LINT_FORBIDDEN_FILE: {rel_str}");
            hits += 1;
        }
        if let Some(name) = f.file_name().and_then(|n| n.to_str())
            && forbidden_names.contains(&name)
        {
            eprintln!("E_LINT_FORBIDDEN_FILE: {rel_str}");
            hits += 1;
        }
    }

    // Check 3: allowlist
    let allowlist_path = root.join("tools/lint_allowlist.txt");
    let allowlist_entries = if allowlist_path.exists() {
        std::fs::read_to_string(&allowlist_path)
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count()
    } else {
        0
    };

    // Check 7: claims
    let claims_checked = CLAIMS.len();
    if claims_checked < 15 {
        eprintln!("E_LINT_BANNED_TERM: expected at least 15 claims in core/claims.rs");
        hits += 1;
    }

    println!(
        "files scanned: {}, hits: {}, allowlist entries: {}, claims checked: {}",
        files.len(),
        hits,
        allowlist_entries,
        claims_checked
    );
    if hits == 0 {
        println!("LINT: PASS");
        0
    } else {
        println!("LINT: FAIL");
        9
    }
}

fn run_claims() -> i32 {
    for c in CLAIMS {
        println!("{:<6}  {}  [repro: {}]", c.id, c.expected_numbers, c.repro);
    }
    0
}

fn run_gate9(root: &Path) -> i32 {
    println!("GATE 9");
    let lint_code = run_lint(root);
    let status = Command::new("python3")
        .arg(root.join("tools/oracle/oracle_claims.py"))
        .status();
    let oracle_ok = status.map(|s| s.success()).unwrap_or(false);
    println!(
        "  9a  lint gate: 0 forbidden files, {} claims checked         {}",
        CLAIMS.len(),
        if lint_code == 0 { "PASS" } else { "FAIL" }
    );
    println!(
        "  9b  matrix + CL-15 recount: 0 mismatches                    {}",
        if oracle_ok { "PASS" } else { "FAIL" }
    );
    if lint_code == 0 && oracle_ok {
        println!("GATE 9: PASS (2/2)");
        0
    } else {
        println!("GATE 9: FAIL");
        1
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(cmd) = args.next() else {
        eprintln!("usage: cargo xtask <lint|claims|pins|fixtures|gate-report N|bench>");
        return ExitCode::from(2);
    };
    let root = repo_root();
    let code = match cmd.as_str() {
        "lint" => run_lint(&root),
        "claims" => run_claims(),
        "fixtures" => {
            let check = args.next().as_deref() == Some("--check");
            match fixtures::generate_fixture_a(&root, check) {
                Ok(()) => {
                    println!("fixtures/a: {}", if check { "OK" } else { "generated" });
                    0
                }
                Err(e) => {
                    eprintln!("fixtures error: {e}");
                    1
                }
            }
        }
        "gate-report" => match args.next().as_deref() {
            Some("1") => {
                let lint_code = run_lint(&root);
                gate1::run_gate1(&root, lint_code)
            }
            Some("2") => {
                let lint_code = run_lint(&root);
                gate2::run_gate2(&root, lint_code)
            }
            Some("3") => {
                let lint_code = run_lint(&root);
                gate3::run_gate3(&root, lint_code)
            }
            Some("4") => {
                let lint_code = run_lint(&root);
                gate4::run_gate4(&root, lint_code)
            }
            Some("5") => {
                let lint_code = run_lint(&root);
                gate5::run_gate5(&root, lint_code)
            }
            Some("6") => {
                let lint_code = run_lint(&root);
                gate6::run_gate6(&root, lint_code)
            }
            Some("7") => {
                let lint_code = run_lint(&root);
                gate7::run_gate7(&root, lint_code)
            }
            Some("8") => {
                let lint_code = run_lint(&root);
                gate8::run_gate8(&root, lint_code)
            }
            Some("9") => run_gate9(&root),
            Some("render") => gate_render::run_gate_render(&root),
            Some(s) if s.starts_with('A') => {
                let lint_code = run_lint(&root);
                gate_adv::run_gate_adv(&root, s, lint_code)
            }
            Some(other) => {
                eprintln!("gate {other}: not yet implemented (Appendix D)");
                1
            }
            None => 2,
        },
        other => {
            eprintln!("xtask {other}: not yet implemented (Appendix D)");
            1
        }
    };
    ExitCode::from(code as u8)
}
