#!/usr/bin/env python3
"""Gate 3 oracle: projection over beta on Fixture A + 19.3 Monte Carlo interval."""

import csv
import hashlib
import json
import math
import statistics
import struct
import sys
from pathlib import Path


def rotl32(v: int, c: int) -> int:
    return ((v << c) | (v >> (32 - c))) & 0xFFFFFFFF


def chacha20_block(key_words: list[int], counter: int) -> list[int]:
    s = [
        0x61707865, 0x3320646E, 0x79622D32, 0x6B206574,
        *key_words,
        counter, 0, 0, 0,
    ]
    init = list(s)
    for _ in range(10):
        for a, b, c, d in [
            (0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15),
            (0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14),
        ]:
            s[a] = (s[a] + s[b]) & 0xFFFFFFFF; s[d] = rotl32(s[d] ^ s[a], 16)
            s[c] = (s[c] + s[d]) & 0xFFFFFFFF; s[b] = rotl32(s[b] ^ s[c], 12)
            s[a] = (s[a] + s[b]) & 0xFFFFFFFF; s[d] = rotl32(s[d] ^ s[a], 8)
            s[c] = (s[c] + s[d]) & 0xFFFFFFFF; s[b] = rotl32(s[b] ^ s[c], 7)
    return [(s[i] + init[i]) & 0xFFFFFFFF for i in range(16)]


def inv_normal_cdf(p: float) -> float:
    a = [-3.969683028665376e+01, 2.209460984245205e+02, -2.759285104469687e+02,
         1.383577518672690e+02, -3.066479806614716e+01, 2.506628277459239e+00]
    b = [-5.447609879822406e+01, 1.615858368580409e+02, -1.556989798598866e+02,
         6.680131188771972e+01, -1.328068155288572e+01]
    c = [-7.784894002430293e-03, -3.223964580411365e-01, -2.400758277161838e+00,
         -2.549732539343734e+00, 4.374664141464968e+00, 2.938163982698783e+00]
    d = [7.784695709041462e-03, 3.224671290700398e-01, 2.445134137142996e+00,
         3.754408661907416e+00]
    p_low = 0.02425
    if p < p_low:
        q = math.sqrt(-2.0 * math.log(p))
        return (((((c[0]*q+c[1])*q+c[2])*q+c[3])*q+c[4])*q+c[5]) / ((((d[0]*q+d[1])*q+d[2])*q+d[3])*q+1.0)
    elif p <= 1.0 - p_low:
        q = p - 0.5
        r = q * q
        return (((((a[0]*r+a[1])*r+a[2])*r+a[3])*r+a[4])*r+a[5])*q / (((((b[0]*r+b[1])*r+b[2])*r+b[3])*r+b[4])*r+1.0)
    else:
        q = math.sqrt(-2.0 * math.log(1.0 - p))
        return -(((((c[0]*q+c[1])*q+c[2])*q+c[3])*q+c[4])*q+c[5]) / ((((d[0]*q+d[1])*q+d[2])*q+d[3])*q+1.0)


def percentile_linear(sorted_vals: list[float], p: float) -> float:
    n = len(sorted_vals)
    h = (n - 1) * p
    lo = math.floor(h)
    frac = h - lo
    if lo + 1 < n:
        return sorted_vals[lo] + frac * (sorted_vals[lo + 1] - sorted_vals[lo])
    return sorted_vals[lo]


def main() -> int:
    root = Path(__file__).resolve().parents[2]
    groups: dict[tuple[float, float], list[tuple[float, float]]] = {}
    with (root / "fixtures" / "a" / "data.csv").open("r", encoding="utf-8") as f:
        for rec in csv.DictReader(f):
            key = (float(rec["N_t"]), float(rec["L"]))
            groups.setdefault(key, []).append((float(rec["chi_sub"]), float(rec["chi_err"])))

    keys = sorted(groups.keys())
    means = [sum(v for v, _ in groups[k]) / len(groups[k]) for k in keys]
    maxs = [max(v for v, _ in groups[k]) for k in keys]
    medians = [percentile_linear(sorted(v for v, _ in groups[k]), 0.5) for k in keys]
    counts = [len(groups[k]) for k in keys]

    # Cell 0 Monte Carlo (seed=12345, draws=1000)
    cell0 = groups[keys[0]]
    digest = hashlib.sha256(struct.pack("<QQ", 12345, 0)).digest()
    key_words = list(struct.unpack("<8I", digest))
    words: list[int] = []
    ctr = 0
    draws_out = []
    for _ in range(1000):
        s_val = 0.0
        for v, sig in cell0:
            if not words:
                words = chacha20_block(key_words, ctr)
                ctr += 1
            w = words.pop(0)
            z = inv_normal_cdf((w + 0.5) / 4294967296.0)
            s_val += v + sig * z
        draws_out.append(s_val / len(cell0))
    draws_out.sort()
    mc_lo = percentile_linear(draws_out, 0.05)
    mc_hi = percentile_linear(draws_out, 0.95)

    out_dir = root / "target" / "oracle"
    out_dir.mkdir(parents=True, exist_ok=True)
    out = {
        "cells": len(keys),
        "counts": {"min": min(counts), "median": statistics.median(counts), "max": max(counts)},
        "mean": means,
        "max": maxs,
        "median": medians,
        "cell0_mc": {"lo": mc_lo, "hi": mc_hi, "half_width": 0.5 * (mc_hi - mc_lo)},
    }
    (out_dir / "oracle_gate3.json").write_text(json.dumps(out, indent=2) + "\n")
    print(f"oracle_gate3: cells={len(keys)} counts={min(counts)}/{statistics.median(counts)}/{max(counts)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
