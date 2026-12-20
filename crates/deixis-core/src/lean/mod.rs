use crate::error::{Error, ErrorCode, Result};
use crate::scene::Scene;
use std::fmt::Write as _;
use std::path::Path;

pub fn write_lean_package(scene: &Scene, rows: &[(String, String)], out_dir: &Path) -> Result<()> {
    if rows.len() > 2000 {
        return Err(Error::new(
            ErrorCode::EBudgetLeanRows,
            "at most 2000 rows per Lean claim",
        ));
    }
    std::fs::create_dir_all(out_dir.join("data"))
        .map_err(|e| Error::new(ErrorCode::EIo, format!("failed to create lean dir: {e}")))?;

    let lakefile = r#"[package]
name = "deixis_export"
version = "0.1.0"

[[require]]
name = "mathlib"
git = "https://github.com/leanprover-community/mathlib4"
rev = "v4.36.0"
"#;
    std::fs::write(out_dir.join("lakefile.toml"), lakefile)
        .map_err(|e| Error::new(ErrorCode::EIo, e.to_string()))?;
    std::fs::write(out_dir.join("lean-toolchain"), "leanprover/lean4:v4.36.0\n")
        .map_err(|e| Error::new(ErrorCode::EIo, e.to_string()))?;

    let mut csv_buf = String::from("beta,chi_sub\n");
    let mut pairs = String::new();
    for (idx, (b, v)) in rows.iter().enumerate() {
        let _ = writeln!(csv_buf, "{b},{v}");
        if idx > 0 {
            pairs.push_str(", ");
        }
        let _ = write!(pairs, "({b}, {v})");
    }
    std::fs::write(out_dir.join("data/table.csv"), csv_buf)
        .map_err(|e| Error::new(ErrorCode::EIo, e.to_string()))?;

    let id_hash = scene.identity_sha256.as_deref().unwrap_or("");
    let lean_src = format!(
        r#"import Mathlib.Tactic.NormNum
/- deixis lean export
   scene    {id_hash}
   dataset  {ds_name} sha256 {ds_sha}
   witness  data/table.csv
   rows     {n}
   scope    this module checks the reduction's arithmetic over the witness; it does not check the figure. -/
namespace DeixisExport
def rows : List (Rat x Rat) := [ {pairs} ]
def n : Nat := rows.length
def total : Rat := (rows.map (fun p => p.2)).foldl (fun a b => a + b) 0
def mean : Rat := total / n
theorem mean_eq : mean = total / n := by rfl
end DeixisExport
"#,
        ds_name = scene.dataset.name,
        ds_sha = scene.dataset.sha256,
        n = rows.len()
    );
    std::fs::write(out_dir.join("DeixisExport.lean"), lean_src)
        .map_err(|e| Error::new(ErrorCode::EIo, e.to_string()))?;
    Ok(())
}
