/// Claims register from Section 3 of docs/BUILD-SPEC-v3.txt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimSpec {
    pub id: &'static str,
    pub statement: &'static str,
    pub expected_numbers: &'static str,
    pub repro: &'static str,
}

pub const CLAIMS: &[ClaimSpec] = &[
    ClaimSpec {
        id: "CL-01",
        statement: "A figure states its own reduction, in words and numbers, on its face.",
        expected_numbers: "12 generated caption lines, 4 of them containing a reduced quantity; every number recomputed by gate 8c; prior art 0 of 163 (M04)",
        repro: "cargo xtask gate-report 8 ; cargo xtask claims",
    },
    ClaimSpec {
        id: "CL-02",
        statement: "Value, uncertainty and support are three channels with three legends and three independent scales.",
        expected_numbers: "3 legends, 3 ranges, 0 channels resolving to a default colour when the column is absent (gate 5b), 0 colormaps outside the allowlist (5e)",
        repro: "cargo xtask gate-report 5",
    },
    ClaimSpec {
        id: "CL-03",
        statement: "Uncertainty survives the reduction.",
        expected_numbers: "Monte Carlo half width within 5% of the analytic 1.6449 sigma on 12 cells; oracle agreement 1e-12 (gate 3d)",
        repro: "cargo xtask gate-report 3 ; python3 tools/oracle/oracle_gate3.py",
    },
    ClaimSpec {
        id: "CL-04",
        statement: "A cell with no samples is drawn as absent and named as absent, never as zero.",
        expected_numbers: "7 injected NaNs produce 7 missing, 273 drawn, 0 zero bytes in any buffer (gate 1d); 0 cells with n below the threshold drawn as data (5f)",
        repro: "cargo xtask gate-report 1 ; cargo xtask gate-report 5",
    },
    ClaimSpec {
        id: "CL-05",
        statement: "The numbers behind the picture are the numbers in the picture.",
        expected_numbers: "280 CSV rows against 280 drawn samples, 0 mismatches, and the CSV's value column equals the float64 dump exactly (gate 1e)",
        repro: "cargo xtask gate-report 1 ; python3 tools/oracle/oracle_gate1.py",
    },
    ClaimSpec {
        id: "CL-06",
        statement: "Repeated measurements are counted, never collapsed.",
        expected_numbers: "40 duplicates in fixture A, 40 counted in the caption, per-cell counts including them (gate 1f)",
        repro: "cargo xtask gate-report 1",
    },
    ClaimSpec {
        id: "CL-07",
        statement: "The same data and the same scene give the same bytes.",
        expected_numbers: "3 runs, 3 identical array hashes, 3 identical identity hashes (gate 1g); bit-identical on one platform, 1e-12 across platforms (H5)",
        repro: "cargo xtask gate-report 1 ; deixis verify <scene>",
    },
    ClaimSpec {
        id: "CL-08",
        statement: "The figure can be checked without the tool.",
        expected_numbers: "identity hash present in scene.json, in the PNG's tEXt chunk, and in the caption; verify re-renders and compares bytes (gates 8a, 8b)",
        repro: "cargo xtask gate-report 8",
    },
    ClaimSpec {
        id: "CL-09",
        statement: "The window and the file are one renderer.",
        expected_numbers: "0 differing pixels in the plot-area rectangle between the two paths at the same size; the panel regions differ in at least 5% of their pixels (gates 7a, 7b)",
        repro: "cargo xtask gate-report 7",
    },
    ClaimSpec {
        id: "CL-10",
        statement: "The colour is safe for colour-vision deficiency.",
        expected_numbers: "deuteranope separability of the value channel at least 20 of 255 mean channel distance between adjacent LUT steps; 0 banned maps registered (gate 5g)",
        repro: "cargo xtask gate-report 5",
    },
    ClaimSpec {
        id: "CL-11",
        statement: "Metadata is enforced, not guessed.",
        expected_numbers: "11 required-field refusals, each with its own code, 0 fields inferred from shape or name (gate 1c)",
        repro: "cargo xtask gate-report 1",
    },
    ClaimSpec {
        id: "CL-12",
        statement: "Small multiples state what each panel holds.",
        expected_numbers: "3 panels, 3 strips, each carrying a value and an N, 0 panels without a strip (gate 6a)",
        repro: "cargo xtask gate-report 6",
    },
    ClaimSpec {
        id: "CL-13",
        statement: "The stated uncertainty can be audited.",
        expected_numbers: "a Lean module whose literals equal the CSV's 20 selected values exactly (A8a PASS); A8b not run (no elan/lake toolchain)",
        repro: "cargo xtask gate-report A8 ; make lean-gate",
    },
    ClaimSpec {
        id: "CL-14",
        statement: "The prior art was checked before the claim was made.",
        expected_numbers: "163 tools, 54 capabilities, the counts of section 4 (CL-15) recomputed from docs/FEATURE-MATRIX.txt and compared, 0 mismatches (gate 9b)",
        repro: "cargo xtask gate-report 9 ; cargo xtask claims",
    },
    ClaimSpec {
        id: "CL-15",
        statement: "Every count stated about a table in this spec matches the table's rows.",
        expected_numbers: "6 prior-art rows in section 4.2, 24 core features in section 5, 40 advanced features (distinct T2 ids; A8 is a stage with no T2 id, so counting by stage gives 41) in section 25, 20 later features in section 7.1, 2 permanent refusals in section 7.2, 9 conflicts in section 7.3",
        repro: "cargo xtask gate-report 9 ; cargo xtask claims",
    },
];
