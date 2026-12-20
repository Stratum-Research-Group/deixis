#!/usr/bin/env python3
"""Gate 1 oracle: independent selection of Fixture A (N_t=4, L=32) from CSV."""

import csv
import json
import sys
from pathlib import Path


def main() -> int:
    root = Path(__file__).resolve().parents[2]
    csv_path = root / "fixtures" / "a" / "data.csv"
    rows = []
    with csv_path.open("r", encoding="utf-8") as f:
        for rec in csv.DictReader(f):
            if float(rec["N_t"]) == 4.0 and float(rec["L"]) == 32.0:
                rows.append({"beta": float(rec["beta"]), "chi_sub": float(rec["chi_sub"])})

    betas = [r["beta"] for r in rows]
    vals = [r["chi_sub"] for r in rows]
    out_dir = root / "target" / "oracle"
    out_dir.mkdir(parents=True, exist_ok=True)
    out = {
        "rows": len(rows),
        "bounds": {
            "x": [min(betas), max(betas)],
            "y": [min(vals), max(vals)],
        },
        "selection": rows,
    }
    (out_dir / "oracle_gate1.json").write_text(json.dumps(out, indent=2) + "\n")
    print(f"oracle_gate1: rows={len(rows)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
