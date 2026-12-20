#!/usr/bin/env python3
"""Gate 9b oracle: recounts docs/FEATURE-MATRIX.txt and docs/BUILD-SPEC-v3.txt tables."""

import json
import re
import sys
from pathlib import Path


def recount_matrix(matrix_path: Path) -> dict:
    text = matrix_path.read_text(encoding="utf-8")
    targets = {
        "M01": 14,
        "M02": 5,
        "M03": 21,
        "M04": 0,
        "M40": 6,
        "M54": 1,
    }
    found = {}
    for line in text.splitlines():
        m = re.match(r"^\s*(M\d{2})\b.*?\b(\d+)/163\b", line)
        if m and m.group(1) in targets:
            found[m.group(1)] = int(m.group(2))
    return {"expected": targets, "recounted": found}


def recount_spec_tables(spec_path: Path) -> dict:
    text = spec_path.read_text(encoding="utf-8")
    t1_ids = set(re.findall(r"^\s*(T1-\d{2})\b", text, re.MULTILINE))
    t2_ids = set(re.findall(r"\b(T2-\d{2})\b", text))
    t3_ids = set(re.findall(r"^\s*(T3-\d{2})\b", text, re.MULTILINE))
    r_ids = set(re.findall(r"^\s*(R-[12])\b", text, re.MULTILINE))
    # Section 4.2 rows
    m_rows = set(re.findall(r"^\s*(M\d{2})\s+", text, re.MULTILINE))
    # Section 7.3 conflicts numbered 1..9
    conflicts = set(re.findall(r"^\s{4}([1-9])\s+[A-Z]", text, re.MULTILINE))
    return {
        "prior_art_rows": len(m_rows),
        "core_features": len(t1_ids),
        "advanced_features": len(t2_ids),
        "later_features": len(t3_ids),
        "permanent_refusals": len(r_ids),
        "conflicts": len(conflicts),
    }


def main() -> int:
    root = Path(__file__).resolve().parents[2]
    matrix = recount_matrix(root / "docs" / "FEATURE-MATRIX.txt")
    tables = recount_spec_tables(root / "docs" / "BUILD-SPEC-v3.txt")

    mismatches = 0
    for k, exp in matrix["expected"].items():
        if matrix["recounted"].get(k) != exp:
            mismatches += 1

    expected_tables = {
        "prior_art_rows": 6,
        "core_features": 24,
        "advanced_features": 40,
        "later_features": 20,
        "permanent_refusals": 2,
        "conflicts": 9,
    }
    for k, exp in expected_tables.items():
        if tables.get(k) != exp:
            mismatches += 1

    out = {
        "matrix": matrix,
        "tables": {"expected": expected_tables, "recounted": tables},
        "mismatches": mismatches,
    }
    out_dir = root / "target" / "oracle"
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / "oracle_claims.json").write_text(json.dumps(out, indent=2) + "\n")
    print(json.dumps(out))
    return 0 if mismatches == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
