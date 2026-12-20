#!/usr/bin/env python3
"""Run all oracle scripts and write target/oracle/*.json."""

import subprocess
import sys
from pathlib import Path


def main() -> int:
    oracle_dir = Path(__file__).resolve().parent
    for script in ["oracle_claims.py", "oracle_gate1.py", "oracle_gate3.py"]:
        res = subprocess.run([sys.executable, str(oracle_dir / script)], check=False)
        if res.returncode != 0:
            return res.returncode
    return 0


if __name__ == "__main__":
    sys.exit(main())
