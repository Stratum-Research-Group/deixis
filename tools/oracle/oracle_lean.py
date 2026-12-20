#!/usr/bin/env python3
"""Gate A8a oracle: checks DeixisExport.lean literals against data/table.csv."""

import csv
import re
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) < 2:
        print("usage: oracle_lean.py <lean_pkg_dir>", file=sys.stderr)
        return 2
    pkg = Path(sys.argv[1])
    lean_text = (pkg / "DeixisExport.lean").read_text(encoding="utf-8")
    for banned in ("native_decide", "sorry", "admit", "axiom"):
        if re.search(rf"\b{banned}\b", lean_text):
            print(f"E_LEAN_BANNED_TOKEN: {banned}", file=sys.stderr)
            return 1
    m = re.search(r"def rows : List \(Rat x Rat\) := \[(.*?)\]", lean_text, re.S)
    if not m:
        return 1
    lean_pairs = re.findall(r"\(([^,]+),\s*([^)]+)\)", m.group(1))
    with (pkg / "data" / "table.csv").open("r", encoding="utf-8") as f:
        csv_rows = [(r["beta"], r["chi_sub"]) for r in csv.DictReader(f)]
    if lean_pairs != csv_rows:
        print(f"E_LEAN_LITERAL_MISMATCH: {len(lean_pairs)} vs {len(csv_rows)}", file=sys.stderr)
        return 1
    print(f"oracle_lean: literals={len(lean_pairs)}/{len(csv_rows)} banned=0")
    return 0


if __name__ == "__main__":
    sys.exit(main())
