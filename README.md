<p align="center">
  <img src="assets/brand/deixis-lockup.png" alt="Deixis, Stratum Research Group" width="700" />
</p>

# Deixis

**Scientific Multi-Variable Measurement Viewer with Explicit Provenance**  
*Developed and maintained by **Stratum Research Group**.*

[![Rust](https://img.shields.io/badge/Rust-1.100.1-black.svg)](rust-toolchain.toml)
[![Data](https://img.shields.io/badge/Data-CSV%20%7C%20Parquet%20%7C%20NPY%20%7C%20PLY-3776AB.svg)](#5-data-format--metadata-specification)
[![Determinism](https://img.shields.io/badge/Determinism-SHA--256%20Verified-2ea44f.svg)](#6-scene-manifest--provenance)
[![Feature Matrix](https://img.shields.io/badge/Survey-163%20Tools%20%7C%2084%20Features-4c1.svg)](docs/FEATURE-MATRIX.txt)
[![Organization](https://img.shields.io/badge/Owner-Stratum%20Research%20Group-black.svg)](https://github.com/Stratum-Research-Group/deixis)

---

## Contents

1. [Overview & Motivation](#1-overview--motivation)
2. [Mathematical & Provenance Invariants](#2-mathematical--provenance-invariants)
3. [Architecture](#3-architecture)
4. [Quick Start](#4-quick-start)
5. [Data Format & Metadata Specification](#5-data-format--metadata-specification)
6. [Scene Manifest & Provenance](#6-scene-manifest--provenance)
7. [Rendering & Export Backends](#7-rendering--export-backends)
8. [CLI Reference Manual](#8-cli-reference-manual)
9. [Exit Status & Error Codes](#9-exit-status--error-codes)
10. [Desktop GUI Manual](#10-desktop-gui-manual)
11. [Feature Matrix (`docs/FEATURE-MATRIX.txt`)](#11-feature-matrix-docsfeature-matrixtxt)
12. [Build, Oracles, Gates & CI](#12-build-oracles-gates--ci)
13. [Out of Scope & Naming](#13-out-of-scope--naming)

---

## 1. Overview & Motivation

**Deixis** is a standalone native Rust application for inspecting, slicing, reducing, extracting level sets from, and exporting multi-variable scientific measurements — while stating **on the figure itself** exactly what was done to the data.

*Deixis* (Greek) is the pointing function of language: words whose reference depends on context. That is this tool's job — to point explicitly at which coordinates are shown, which are held fixed, which are collapsed by a named reduction operator, and how many samples support each drawn value.

### Why This Exists

Most visualisers that plot high-dimensional data share a quiet failure mode: they take parameters via sliders, collapse undrawn axes implicitly, mix colour into coordinate semantics, and present the result as a picture of the whole space. A slider is a constant, not an axis; a colour is not a coordinate. Every such figure is a slice or a projection, and hiding that fact manufactures structure that is not in the data.

Deixis enforces the opposite contract in one native binary:
- No ingest without declared metadata (`deixis.dataset/1`).
- No reduction without an explicit operator (`mean`, `sum`, `max`, `min`, or `quantile` at a stated `q`).
- Value, uncertainty, and support are three separate channels with separate scales and legends.
- Every figure is paired with a canonical `scene.json` manifest and a `table.csv` table behind the drawn values.
- Two SHA-256 hashes (`identity_sha256` and `render_sha256`) distinguish a data/scene change from a renderer change.

---

## 2. Mathematical & Provenance Invariants

These rules are enforced across `deixis-core`, `deixis-render`, `deixis-app`, `deixis-cli`, and `xtask`:

| Invariant | Contract |
|---|---|
| **No dimension counting** | Never count inputs + outputs as a "dimension count". State how many axes a dataset has and which role each axis plays (`shown`, `held`, or `reduced`). |
| **Slicing vs projection** | A **slice** holds an axis at a value (keeping rows). A **projection** collapses an axis many-to-one with a declared reduction operator (`mean`, `sum`, `max`, `min`, `quantile`). There is no silent default operator. |
| **Explicit sample states** | Every sample carries `SampleState` (`crates/deixis-core/src/state.rs`): `Drawn = 0`, `Missing = 1`, `NonFinite = 2`, `BelowDetection = 3`. Missing, non-finite, and below-detection entries are counted and never coerced to zero. |
| **No invented uncertainty** | `value` is required; `uncertainty` and `support` are optional and must be declared. If uncertainty is absent, propagation is refused (`E_UNCERTAINTY_NOT_SUPPLIED`) and positions are declared nominal only. |
| **Duplicate counting** | Repeated measurements at identical coordinates are counted, never silently collapsed. De-duplication requires an explicit `--dedupe` rule. |
| **Orthographic by default** | Measurement figures use orthographic projection. Perspective rendering requires explicit labelling. |
| **Perceptually uniform colour** | Allowlist (`crates/deixis-core/src/colormap.rs`): `viridis`, `cividis`, `magma`, `inferno`, `gray`. Banned: `jet`, `rainbow`, `hsv`, `turbo`, `gist_rainbow`, `nipy_spectral`, `afmhot`, `brg`, `bwr` (`E_COLORMAP_BANNED`, exit `5`). |
| **Deterministic canonical output** | `scene.json` uses sorted keys at every level, no insignificant whitespace, `ryu` shortest round-trip floats, UTF-8 without BOM, and one trailing newline. |
| **Explicit stochasticity gate** | `Scene::to_dot()` / `Scene::to_mermaid()` refuse (`E_VERIFY_SCENE_MISMATCH`) if `stochastic == true` and `prng_seed` is `None`. Unattributed non-stochastic declarations are explicitly labelled `declarer not recorded`. |
| **Read-only against input** | Input dataset files are never mutated. |
| **No runtime web stack** | No browser, no JavaScript, no Python at runtime. Python under `tools/oracle/` is strictly for offline gate oracles. |

---

## 3. Architecture

Deixis is a pinned Rust workspace (`rustc 1.100.1`, `rustfmt`, `clippy`, minimal profile in [rust-toolchain.toml](rust-toolchain.toml)):

| Path | Role |
|---|---|
| `crates/deixis-core` | Core library: metadata validation (`dataset/meta.rs`), loaders (`dataset/load.rs`: CSV, Parquet, NPY, ASCII PLY, `DatasetLoader` trait), `axes`, `grid`, `cell`, `state`, `to_f32`, `slice`, `project`, `levelset` (marching cubes, shells, `components`, `is_closed`, `area`, `resample_points`, `Mesh::to_obj`), `colormap`, `cvd`, `panel`, `caption`, `rng`, `normal`, `hash` (SHA-256), `scene` (`deixis.scene/1`, canonical writer, DOT/Mermaid/BibTeX), `export` (`ingest_to_scene`, `project_to_scene`, `write_npz`), `lean`, `claims`, and `error`. |
| `crates/deixis-render` | Deterministic rendering & vector export: PNG rasterizer (`render_scene_pixels`, `export_png`), SVG exporter with RDF/Dublin-Core `<metadata>` (`svg.rs`), PDF 1.4 exporter (`pdf.rs`), and 3D level-set Lambertian orthographic rasterizer (`mesh3d.rs`: `rasterize_mesh_3d`, `rasterize_mesh_3d_orbit`). |
| `crates/deixis-app` | Native desktop GUI built on `winit` + `egui-wgpu` + `egui-winit` + `egui`: `Session`, `Command`, `CameraState`, `UiTheme`, `CvdPreview`, `ExportFormat`, `ViewTab`, `draw_ui`, `letterboxed_figure_rect`, `letterboxed_plot_rect`, `egui_plot_placement`, `apply_preview_filters`, and `run_window` (with system sans-serif TTF loading). |
| `crates/deixis-cli` | Standalone `deixis` binary implementing 23 CLI verbs (pipeline, export, verification, inspection, conversion, reporting, and benchmarking). |
| `crates/xtask` | Workspace automation and gate runner: `lint`, `claims`, `pins`, `fixtures`, `bench`, `gate-report 1..9`, `gate-report A1..A8`, and `gate-report render` (`R1`–`R17`). |
| `tools/oracle/` | Offline Python 3 + NumPy reference oracles (`run_all.py`, `oracle_gate1.py`, `oracle_gate3.py`, `oracle_claims.py`, `oracle_lean.py`). |
| `fixtures/a/` | Tracked reference fixture (`data.csv` + `dataset.json`). |
| `assets/` | Brand lockup, mark, and bundled Space Grotesk fonts (`OFL.txt`). |
| `.github/workflows/ci.yml` | GitHub Actions workflow installing `python3-numpy` + X11/Wayland/GL/font libs + `xvfb`, running `make oracle`, then individual steps for `gate-1`–`gate-9`, `gate-render`, and `lint`. |

```mermaid
flowchart LR
  Input["Dataset + dataset.json"] --> Core["deixis-core<br/>(validate, slice, project, levelset)"]
  Core --> Scene["scene.json + table.csv<br/>(identity_sha256, table_sha256)"]
  Scene --> Render["deixis-render<br/>(PNG / SVG / PDF / mesh3d)"]
  Scene --> App["deixis-app<br/>(winit / wgpu / egui)"]
  Scene --> CLI["deixis-cli<br/>(verify / report / diff / lean)"]
  Render --> Hash["render_sha256"]
```

---

## 4. Quick Start

### Prerequisites

- **Rust `1.100.1`** (pinned by `rust-toolchain.toml` via `rustup`)
- **Python 3 + NumPy** (only needed for `make oracle` and gate verification)
- **Linux system libraries** (for building the native GUI): `pkg-config`, `libxkbcommon-dev`, `libwayland-dev`, `libgl1-mesa-dev`, `libfontconfig1-dev`

### Build & Run

```bash
# Release build
make build

# Run unit tests across the workspace
make test

# Inspect a dataset before ingesting
./target/release/deixis info fixtures/a
./target/release/deixis check fixtures/a

# Ingest fixture A into a scene directory
./target/release/deixis ingest fixtures/a --out /tmp/scene_a --hold N_t=4 --hold L=16

# Project (reduce) along beta with mean operator
./target/release/deixis project fixtures/a --reduce beta --operator mean --out /tmp/proj_a

# Export PNG, SVG, and PDF
./target/release/deixis export /tmp/scene_a --svg --pdf

# Recompute and verify scene, table.csv, and rendered bytes
./target/release/deixis verify /tmp/scene_a --render

# Open the interactive desktop window
./target/release/deixis view fixtures/a --scene-out /tmp/scene_a
```

---

## 5. Data Format & Metadata Specification

A dataset is a directory containing one data file and one `dataset.json` (`format: "deixis.dataset/1"`), or a data file passed with `--metadata <path>`.

### Supported Shapes (`DatasetKind`)

| Kind | Description | Typical Formats |
|---|---|---|
| `table` | Tabular measurement rows with named axis and channel columns | CSV, TSV, Parquet |
| `tensor` | Dense rectilinear array with named axes and coordinate descriptors (`linear`, `array`, or `index`) | NPY (with NPZ writer in `export.rs`) |
| `points` | Unstructured point set with per-point scalar channels | CSV, ASCII PLY |

### Required & Optional Metadata Fields (`crates/deixis-core/src/dataset/meta.rs`)

- `format`: `"deixis.dataset/1"`
- `kind`: `"table" | "tensor" | "points"`
- `data_file`: relative path to the data file
- `sha256`: 64-hex-char SHA-256 digest of `data_file`
- `axes`: array of `{name, unit, kind: "continuous" | "discrete", column?, size?, coords?, domain?}`
- `channels`:
  - `value` (required): `{column, unit, description}`
  - `uncertainty` (optional): `{column, unit, kind, independence}`
  - `support` (optional): `{column, unit, kind}`
- `missing` (optional): `{markers: [...]}` (defaults: `""`, `"NA"`, `"N/A"`, `"nan"`, `"NaN"`, `"--"`)
- `below_detection` (optional): `{column, threshold, rule, note}`
- `duplicates` (optional): `{policy}`

### Example (`fixtures/a/dataset.json`)

```json
{
  "format": "deixis.dataset/1",
  "kind": "table",
  "data_file": "data.csv",
  "sha256": "e2605cd58684c13e39d394fb45eb05e4ffc39ee27bbccc7f38312ca96ae6654b",
  "axes": [
    { "name": "beta", "unit": "1", "kind": "continuous", "column": "beta" },
    { "name": "N_t",  "unit": "1", "kind": "discrete",   "column": "N_t" },
    { "name": "L",    "unit": "1", "kind": "discrete",   "column": "L" }
  ],
  "channels": {
    "value":       { "column": "chi_sub",   "unit": "1", "description": "magnetic susceptibility" },
    "uncertainty": { "column": "chi_err",   "unit": "1", "kind": "std",   "independence": "independent" },
    "support":     { "column": "n_configs", "unit": "1", "kind": "count" }
  },
  "duplicates": { "policy": "count" }
}
```

---

## 6. Scene Manifest & Provenance

A scene directory holds `scene.json` (`format: "deixis.scene/1"`), `table.csv`, and exported figure files.

### Canonical `scene.json` Schema (`crates/deixis-core/src/scene.rs`)

Top-level fields (24 canonical keys):

`format`, `build`, `identity_sha256`, `dataset`, `axes`, `held_fixed`, `operations`, `reduction`, `support_threshold`, `cell_counts`, `duplicates`, `levelset`, `channels`, `panels`, `camera`, `axis_map`, `lighting`, `contours`, `caption`, `viewport`, `counts`, `uncertainty`, `arrays`, `image_chunks`.

### Additional Provenance Fields & Helpers

| Field / Method | Purpose |
|---|---|
| `arrays.table_sha256` | Written by both `ingest_to_scene` and `project_to_scene` **after** the final `table.csv` write and **before** `identity_sha256` is computed. |
| `search_path: Vec<SelectionStep>` | Records evaluated `{holds, isovalue, chosen_by}` steps in order so readers see how many views were collapsed into the figure. |
| `ChosenBy` | Enum: `hand`, `otsu`, `percentile`, `fixed_by_protocol`. |
| `figure_family: Option<FigureFamily>` | `validate_member(colormap, vmin, vmax)` refuses export on range/colormap mismatch across figures in a family. |
| `null_result: Option<DeclaredNullResult>` | Records `{region, threshold, chosen_by, samples_examined}` for declared null results. |
| `upstream_provenance: Option<UpstreamProvenance>` | `Known(Vec<String>)` or `Unknown`. |
| `is_feature_resolved(span, h)` | Resolution adequacy check (`span > 2.0 * h`). |
| `stochastic` / `stochastic_declared_by` / `prng_seed` | Explicit replayability declaration. Seedless stochastic export is refused (`E_VERIFY_SCENE_MISMATCH`); unattributed declarations print `declarer not recorded`. |
| `Scene::to_dot()` / `Scene::to_mermaid()` | Emits transformation chain `dataset -> op_0..op_n -> support -> scene` with parameters and `"collapsed from N evaluated views"`. |
| `Scene::to_bibtex()` | Emits a `@dataset` BibTeX entry with `scene_sha256`, `dataset_sha256`, and `Deixis v<version>`. |

### Dual-Hash Provenance & 3-State Verification

- `identity_sha256`: SHA-256 over canonical `scene.json` with `build` and `identity_sha256` cleared.
- `render_sha256`: SHA-256 over the rendered image bytes.
- `deixis verify` validates `identity_sha256`, validates `arrays.table_sha256` (rejecting non-string or invalid hex with `E_VERIFY_TABLE_MISMATCH`, exit `8`), and prints `table_ok=verified|skipped|absent`. With `--render`, it re-renders into a temporary directory and compares raw PNG bytes against on-disk `render.png`.

---

## 7. Rendering & Export Backends

| Backend | Module | Notes |
|---|---|---|
| **PNG** | `crates/deixis-render/src/lib.rs` | Fixed `1600×1000` canvas, plot rectangle `(80, 80, 1440, 840)`, ticks, labels, viridis legend swatch, caption overlay, and embedded `deixis.scene` / `deixis.dataset` PNG `tEXt` chunks. |
| **SVG** | `crates/deixis-render/src/svg.rs` | Vector SVG export with embedded RDF/Dublin-Core `<metadata>` (`dc:title`, `dc:identifier: sha256:...`). |
| **PDF** | `crates/deixis-render/src/pdf.rs` | Vector PDF 1.4 export with ticks, legend, and caption text lines. |
| **3D Mesh (`mesh3d`)** | `crates/deixis-render/src/mesh3d.rs` | Fixed-v1 Lambertian lighting, orthographic projection, Z-buffered rasterization, and `rasterize_mesh_3d_orbit` for interactive orbit offsets. |
| **OBJ** | `crates/deixis-core/src/levelset/mod.rs` | `Mesh::to_obj()` Wavefront OBJ exporter. |
| **PGFPlots** | `crates/deixis-app/src/lib.rs` | `ExportFormat::PgfPlots` writes `render.tex` from the GUI exporter. |

---

## 8. CLI Reference Manual

Run `deixis <verb> --help` for authoritative flag parsing (`crates/deixis-cli/src/main.rs`).

### Pipeline & Viewing

```bash
deixis ingest <input> --out <scene_dir> [--metadata <dataset.json>] [--hold <axis=value>]... [--force]
deixis slice <input> --out <scene_dir> [--metadata <dataset.json>] [--hold <axis=value>]... [--dedupe <rule>]
deixis project <input> --reduce <axis> --operator <mean|sum|max|min|quantile> [--q <p>] --out <scene_dir>
                       [--metadata <dataset.json>] [--hold <axis=value>]... [--uncertainty <rule>]
                       [--draws <n>] [--seed <n>] [--support-threshold <n>]
deixis export <scene_dir> [--out <path>] [--svg] [--pdf]
deixis view <input> [--metadata <dataset.json>] [--scene-out <scene_dir>]
```

- `project` calls `project_to_scene(...)`, writing `scene.reduction`, `scene.cell_counts`, `arrays.table_sha256`, recomputed `identity_sha256`, and `table.csv` (one row per cell).
- `export` writes `render.png` by default and optionally `render.svg` (`--svg`) and `render.pdf` (`--pdf`).

### Verification & Inspection

```bash
deixis verify <scene_dir> [--render]
deixis info <input> [--metadata <dataset.json>]
deixis check <input> [--metadata <dataset.json>]
deixis validate-meta <dataset.json>
deixis diff <scene_a.json> <scene_b.json>
deixis peek <input> [--metadata <dataset.json>]
deixis conflicts <input> [--metadata <dataset.json>]
deixis manifest <dir>
deixis sign <scene.json>
deixis verify-paper <tex_dir>
```

### Conversion, Automation, Formal Audit & Utilities

```bash
deixis convert <input> <output> [--metadata <dataset.json>]   # currently supports .csv output
deixis batch <input> --panel <spec> --panel-values <values> --out <dir> [--metadata <dataset.json>]
deixis watch <input> <out_dir> [--metadata <dataset.json>]
deixis replay <session.deixis.jsonl>
deixis report <scene_dir> <out.html>
deixis lean <scene_dir> --out <dir>
deixis bench <input> [--metadata <dataset.json>]
deixis completions <bash|zsh|fish|elvish|powershell>
```

---

## 9. Exit Status & Error Codes

Every error belongs to a closed `ErrorCode` enum (`crates/deixis-core/src/error.rs`):

| Exit | Family | Representative Codes |
|---:|---|---|
| `0` | Success | — |
| `1` | Internal | `E_INTERNAL` |
| `2` | Usage | `E_USAGE`, `E_OUTPUT_EXISTS` |
| `3` | Metadata | `E_METADATA_MISSING`, `E_METADATA_INVALID`, `E_METADATA_FIELDS_MISSING`, `E_AXIS_UNKNOWN`, `E_AXIS_DOMAIN`, `E_AXIS_COORDS`, `E_AXIS_SIZE`, `E_AXIS_NO_ROLE`, `E_UNIT_MISSING`, `E_UNIT_MISMATCH`, `E_OPERATOR_NOT_APPLICABLE` |
| `4` | Dataset & I/O | `E_DATASET_NOT_FOUND`, `E_DATASET_UNREADABLE`, `E_DATASET_HASH_MISMATCH`, `E_DATASET_UNPARSABLE`, `E_DATASET_UNSUPPORTED_SUBSET`, `E_DATASET_KIND_MISMATCH`, `E_IO` |
| `5` | Operations | `E_SHOW_REQUIRED`, `E_SHOW_TOO_MANY`, `E_HOLD_UNKNOWN`, `E_HOLD_DISCRETE_VALUE`, `E_PROJECT_EMPTY`, `E_SLICE_INTERPOLATE_DISCRETE`, `E_PROJECT_OPERATOR_MISSING`, `E_PROJECT_OPERATOR_UNKNOWN`, `E_PROJECT_QUANTILE`, `E_PROJECT_AXIS_HELD`, `E_PROJECT_AXIS_UNKNOWN`, `E_PANEL_AXIS_HELD`, `E_PANEL_VALUES`, `E_SUPPORT_THRESHOLD`, `E_LEVELSET_NOT_GRID`, `E_LEVELSET_EMPTY`, `E_LEVELSET_ISOVALUE`, `E_CHANNEL_UNKNOWN`, `E_CHANNEL_RANGE_INVALID`, `E_COLORMAP_BANNED`, `E_COLORMAP_UNKNOWN`, `E_MAPPING_NOT_ALLOWED` |
| `6` | Uncertainty | `E_UNCERTAINTY_NOT_SUPPLIED`, `E_UNCERTAINTY_CORRELATED_UNSUPPORTED`, `E_UNCERTAINTY_NONLINEAR_OPERATOR`, `E_UNCERTAINTY_INVALID`, `E_UNCERTAINTY_KIND_UNKNOWN` |
| `7` | Render & Export | `E_RENDER_UNAVAILABLE`, `E_RENDER_FAILED`, `E_EXPORT_TABLE_MISMATCH`, `E_CAPTION_FIELD_EMPTY`, `E_CAPTION_OVERFLOW` |
| `8` | Verify | `E_VERIFY_SCENE_MISMATCH`, `E_VERIFY_BUFFER_MISMATCH`, `E_VERIFY_IMAGE_MISMATCH`, `E_VERIFY_TABLE_MISMATCH`, `E_VERIFY_DATASET_MISMATCH`, `E_VERIFY_RENDER_MISMATCH` |
| `9` | Lint | `E_LINT_BANNED_TERM`, `E_LINT_ALLOWLIST`, `E_LINT_FORBIDDEN_FILE` |
| `10` | Budget | `E_BUDGET_VERTICES`, `E_BUDGET_TRIANGLES`, `E_BUDGET_SAMPLES`, `E_BUDGET_PANELS`, `E_BUDGET_TIME`, `E_BUDGET_LEAN_ROWS` |
| `11` | Lean | `E_LEAN_TOOLCHAIN_MISSING`, `E_LEAN_LIBRARY_UNKNOWN`, `E_LEAN_UNSUPPORTED_OPERATOR`, `E_LEAN_LITERAL_MISMATCH`, `E_LEAN_BUILD_FAILED` |

---

## 10. Desktop GUI Manual

Launched via `deixis view <input> [--metadata <dataset.json>] [--scene-out <scene_dir>]`:

- **Menu Bar**:
  - **File**: `Export Figure (E)`, `Reset (R)`
  - **View**: `Figure`, `scene.json Inspector`, `Provenance & Gates`, `Command Palette (Ctrl+K)`, `Settings...`
  - **Help**: `About Deixis`
- **Central Panel**:
  - Fixed `1600×1000` aspect-preserving **letterboxed** figure rectangle (`letterboxed_figure_rect` / `letterboxed_plot_rect`), guaranteeing plot placement never shifts with window resizing.
  - Primary drag pans, secondary drag orbits (`rasterize_mesh_3d_orbit` in `Levelset` mode), scroll wheel zooms (`0.1x`–`20.0x`), double-click resets camera. All camera transforms act inside the view without altering exported PDF layout.
  - Hover displays normalized coordinates and axis units in the status bar and tooltip.
- **Left Control Panel** (`260..=420 px`):
  - Mode (`Figure`, `Slice`, `Project`, `Levelset`), X/Y axis mapping, channel selector (`value`, `uncertainty`, `support`), held-axis controls, operator (`Mean`, `Max`, `Min`), `Isovalue`, `Support`, export format (`PNG`, `SVG`, `PDF`, `PGF`), **Export**, **Reset**, **Undo / Redo**, **Save Preset** (`preset.json`), and **Open Dataset** path inputs (+ drag-and-drop onto the window).
- **Settings Window** (wired controls only):
  - `vmin` / `vmax`
  - `Grayscale print preview` (ITU-R BT.709 luminance via `apply_preview_filters`)
  - `CVD` preview (`Normal`, `Deut`, `Prot`, `Trit`)
  - UI theme (`Dark`, `Light`, `HiCon`)
- **Live `scene.json` Inspector Tab**:
  - Displays canonical `scene.json`, Mermaid and Graphviz DOT provenance graphs (or explicit refusal if stochastic without seed), and **Copy BibTeX**.
- **Keyboard Shortcuts**: `R` (reset), `E` (export), `1`–`4` (mode switch), `Ctrl+K` (command palette).
- **Command Log**: Every `Session::apply` appends to `session.deixis.jsonl` in the scene output directory.

---

## 11. Feature Matrix (`docs/FEATURE-MATRIX.txt`)

Survey baseline: **163 tools across 13 families** (`M01`–`M54`), **84 merged features** (`24` Tier 1 core, `40` Tier 2 advanced, `20` Tier 3 later). Sections 0–8 of [docs/FEATURE-MATRIX.txt](docs/FEATURE-MATRIX.txt) remain intact; Section 9 records post-matrix repository additions.

### Tier 1 — Core (`T1-01` – `T1-24`)

| ID | Feature |
|---|---|
| `T1-01` | Named reduction operator |
| `T1-02` | Named slice with held-fixed coordinates |
| `T1-03` | Support channel: samples per cell |
| `T1-04` | Uncertainty channel, independently mapped |
| `T1-05` | Uncertainty propagated through the reduction |
| `T1-06` | Caption block printed on the figure |
| `T1-07` | CSV export of the reduced grid from the same scene |
| `T1-08` | Deterministic scene hash |
| `T1-09` | Scene file that reproduces the view |
| `T1-10` | Refusal to draw an unsupported cell |
| `T1-11` | Units on every axis and in the caption |
| `T1-12` | Perceptually uniform, colour-vision-safe colormaps only |
| `T1-13` | Second and third legends with their own scales |
| `T1-14` | Level set with the level named on the figure |
| `T1-15` | Headless export and native window from one scene |
| `T1-16` | CLI with explicit flags and explicit refusals |
| `T1-17` | Small multiples over a parameter |
| `T1-18` | Panel strip that states the fixed value and its N |
| `T1-19` | Value and operator named in the colour bar title |
| `T1-20` | Dataset metadata validated on load |
| `T1-21` | Refusal of duplicate coordinates and colliding cells |
| `T1-22` | Triple output: image, CSV, scene, one hash |
| `T1-23` | Read-back verification verb |
| `T1-24` | Text in the figure is generated, never typed |

### Tier 2 — Advanced (`T2-01` – `T2-40`)

| ID | Feature |
|---|---|
| `T2-01` | Probabilistic level set |
| `T2-02` | Uncertainty-suppressing colour budget |
| `T2-03` | Support-suppressed rendering with the threshold named |
| `T2-04` | Marginal and profile side by side |
| `T2-05` | Operator comparison panel |
| `T2-06` | Uncertainty-propagating dimension reduction |
| `T2-07` | Ensemble representations as declared choices |
| `T2-08` | Vector-field uncertainty glyphs |
| `T2-09` | Calibration of the stated uncertainty |
| `T2-10` | Axis switcher that regenerates the caption |
| `T2-11` | Selection in structure space |
| `T2-12` | Linked selection across panels, with the link declared |
| `T2-13` | Interaction provenance |
| `T2-14` | Operation log of the author's reductions |
| `T2-15` | Scene as a link |
| `T2-16` | Self-contained HTML export of the scene |
| `T2-17` | Data embedded in the image file |
| `T2-18` | Machine-readable figure object |
| `T2-19` | Frozen snapshot of the data at figure time |
| `T2-20` | Live view that freezes on export |
| `T2-21` | Time as a scrubbable axis |
| `T2-22` | Tour over more than three axes |
| `T2-23` | Out-of-core read |
| `T2-24` | GPU compute for the reduction, not only the drawing |
| `T2-25` | Per-layer shader for a specialised encoding |
| `T2-26` | Colour-vision simulation as a gate, not an afterthought |
| `T2-27` | Print layout document |
| `T2-28` | Batch figure farm |
| `T2-29` | Report generated from the run |
| `T2-30` | Difference field between two datasets |
| `T2-31` | Per-object measurement channel |
| `T2-32` | Detail on demand that keeps the overview |
| `T2-33` | Text alternative generated from the scene |
| `T2-34` | Smoothing declared with its parameter |
| `T2-35` | Level of detail declared |
| `T2-36` | Refusal when the operator is undefined for the data type |
| `T2-37` | A line saying what the figure is not |
| `T2-38` | Uncertainty of the reduction itself |
| `T2-39` | Support-aware scaling |
| `T2-40` | Provenance manifest with input hashes |

### Tier 3 — Later (`T3-01` – `T3-20`, outside v1)

| ID | Feature | Prior-Art Reference |
|---|---|---|
| `T3-01` | VR and dome output | OpenSpace, Vistle, Slicer, ChimeraX |
| `T3-02` | Remote and client-server render | Vistle, ParaView, trame |
| `T3-03` | In-situ hook for simulators | Ascent, SENSEI, Catalyst |
| `T3-04` | Cinema-style image database | Cinema, Cinema:Deep |
| `T3-05` | Multi-user annotation | webKnossos, CATMAID |
| `T3-06` | Domain plot types | MatterViz (bands, hulls, Fermi surfaces) |
| `T3-07` | Molecular and structural readers | Mol*, ChimeraX, PyMOL, VMD |
| `T3-08` | Standard provenance model | ProvONE, W3C PROV |
| `T3-09` | Workflow version tree | VisTrails |
| `T3-10` | Movie export with the caption in | ParaView, VAPOR, Mayavi |
| `T3-11` | Mesh processing suite | MeshLab, OpenVDB, Open3D |
| `T3-12` | Annotation layers in the scene | napari, Slicer, ITK-SNAP |
| `T3-13` | Spreadsheet view of the data | ParaView, Fiji, Orange |
| `T3-14` | Derived fields from expressions | VisIt expressions, yt derived fields |
| `T3-15` | Notebook embedding of the scene | NGL, fastplotlib, PyVista |
| `T3-16` | Plugin API for domain extensions | napari, ParaView, Mol* |
| `T3-17` | Import of foreign scene formats | Glance (vtkjs), PyVista (glTF) |
| `T3-18` | Statistical overlay, test named | Prism, JMP, bayesplot |
| `T3-19` | Palette chosen under constraints | ColorBrewer |
| `T3-20` | Segmentation inside the viewer | ITK-SNAP, ilastik, Slicer |

### Post-Matrix Repository Additions (Section 9 Audit)

See [docs/FEATURE-MATRIX.txt](docs/FEATURE-MATRIX.txt) Section 9 for the full list of implemented additions not in Sections 0–8, including dual-hash provenance (`identity_sha256` / `render_sha256`), `arrays.table_sha256` 3-state verification, explicit `stochastic` / `prng_seed` gating, `SelectionStep` / `ChosenBy` / `FigureFamily` / `DeclaredNullResult` / `UpstreamProvenance` / `is_feature_resolved`, DOT/Mermaid/BibTeX/OBJ/PGFPlots/SVG-RDF/PDF exports, ASCII PLY reading, `rasterize_mesh_3d_orbit`, Lean audit export (`A8a`), utility CLI verbs, GUI menu/Settings/Inspector, `R1`–`R17` render parity & layout gates, offline dependency test, and GitHub Actions CI.

---

## 12. Build, Oracles, Gates & CI

`Makefile` targets:

```bash
make build        # cargo build --release
make test         # cargo test --workspace
make lint         # cargo fmt --check, clippy --workspace --all-targets -- -D warnings, xtask lint
make fixtures     # generate fixtures via xtask
make oracle       # python3 tools/oracle/run_all.py (requires python3 + numpy)
make gate-1..9    # individual core gates
make gate-render  # render, parity, layout, and camera-invariance gates (R1..R17)
make gates        # gate-1..gate-9, gate-render, lint
make gate-A1..A8  # advanced stage gates
make lean-gate    # A8b (requires elan/lake + online Mathlib)
make all-offline  # lint fixtures oracle gates claims bench
make clean        # cargo clean + remove target/oracle and fixtures/generated
```

### Current Verification Notes

Verified on a **clean tree** at `79fc9221377e401840e5f71645e35b847767bfd7` (code identical to `2458280`; `79fc922` only adds the `oracle` prerequisite in `Makefile`) via `rm -rf target/oracle && make test && make gates`:

- **Binary SHA-256 (dev profile):**
  - `target/debug/xtask`: `f7e0e993ab792eadebcfd175421def938a25d0ffee98abc2bab2fab0f4287aef`
  - `target/debug/deixis`: `35e3c4936ceb529834655a818eab391c3c04f05ce44cb07d68cc9454fdb81ccb`
- **`make test` (`cargo test --workspace`):** `12 passed; 0 failed` (`deixis-core`: `9`, `deixis-app`: `3`, others/doc-tests: `0`).
- **`make gates`:** exit `0` — `oracle` (`mismatches: 0`, `M01..M54` exact, `T1=24, T2=40, T3=20, conflicts=9`, `unchecked=prior_art_rows`), `gate-1` (`10/10`), `gate-2` (`5/5`), `gate-3` (`5/5`), `gate-4` (`5/5`; `4a` `14018` verts / `28032` tris, `4b` `256^3` in `2.119 s` dev profile with `229286` verts / `458568` tris, `4c` wired to `deixis_core::caption::levelset_caption_line`), `gate-5` (`7/7`), `gate-6` (`3/3`), `gate-7` (`4/4`), `gate-8` (`5/5`; `arrays.table_sha256` verified and tampered `table.csv` exits `8` with `E_VERIFY_TABLE_MISMATCH`), `gate-9` (`2/2`), `gate-render` (`18/18`), and `lint` (`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `xtask lint`: `files scanned: 74, hits: 0, claims checked: 15`).
- **`A8b` (`lake build`):** not run in this environment (`SKIP (offline)` without `elan`/`lake` and Mathlib).
- **`tools/oracle/oracle_claims.py`:** recounts `T1`/`T2`/`T3` and Section 6 `conflicts` from `docs/FEATURE-MATRIX.txt` when `docs/BUILD-SPEC-v3.txt` (removed at `625aa95`) is absent, and prints `prior_art_rows` as `unchecked`.

---

## 13. Out of Scope & Naming

### Out of Scope for v1

Embeddings presented as projections (t-SNE, UMAP, PCA), volume rendering of a raw field, random function generation and preset galleries, editing data in the viewer, accounts, cloud sync, VR, dual Y-axes, broken axes, free-form colormap editors, and any dependency on another local project.

### Name

**Deixis** — capitalised in prose, lowercase in code, commands, and extensions (`deixis`, `.deixis`). A figure names both what was requested (`identity_sha256`) and what was drawn (`render_sha256`), so a reader can always tell a data change from a renderer change.
