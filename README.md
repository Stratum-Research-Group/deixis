<p align="center">
  <img src="assets/brand/deixis-lockup.png" alt="Deixis, Stratum Research Group" width="700" />
</p>

# Deixis

**Scientific Multi-Variable Measurement Viewer with Explicit Provenance**
*Developed and maintained by **Stratum Research Group**.*

[![Data](https://img.shields.io/badge/Data-CSV%20%7C%20Parquet%20%7C%20NPY%20%7C%20Zarr-3776AB.svg)](docs/)
[![Determinism](https://img.shields.io/badge/Determinism-Manifest--Verified-2ea44f.svg)](docs/)
[![Rust](https://img.shields.io/badge/Rust-one%20binary-black.svg)](docs/BUILD-SPEC-v3.txt)
[![Organization](https://img.shields.io/badge/Owner-Stratum%20Research%20Group-black.svg)](https://github.com/Stratum-Research-Group/deixis)

---

## Overview

A viewer for real measurements in many variables, which states on every figure exactly what it did to the data.

*Deixis* is the pointing function of language: the words whose reference depends on context. That is this tool's whole job, to point at which coordinates are held and which are shown, so that nothing in a figure is read as something it is not.

## Why this exists

We built Deixis after looking at a lot of toy visualisers that call themselves plotters of high-dimensional functions. They are fun, they are quick to pick up, and they share one shape: you type an expression, it returns a position and a colour per vertex, and the page presents the count of inputs plus outputs as a dimension count.

That count is not a dimension count. A slider is a constant, not an axis. A colour is not a coordinate. Every picture a tool like that makes is a slice, and none of them say so. A viewer that hides which coordinates it collapsed will manufacture structure that is not in the data, and a reader has no way to tell.

That is the gap we saw: there is no scientific version of that app. Something as immediate to use, but which ingests real measurements, declares on the figure what it held fixed and what it showed, and puts the table beside the image so a reader can check the picture without running the tool. Deixis is that.

## What it does

The core is twenty-four features, specified in `docs/BUILD-SPEC-v3.txt` section 5 as `T1-01` to `T1-24`. Each carries the prior-art row it came from and the gate that measures it.

**Data and reduction**

- **Named reduction operator** (`T1-01`). The operator is an enumerated field of the scene, never a default: `mean`, `sum`, `max`, `min` or `quantile` at a stated `q`. Its name is printed in the caption, the legend title and the CSV header, spelled the same way in all three.
- **Named slice with held-fixed coordinates** (`T1-02`). Every axis is drawn, reduced with an operator, or held at a value. The three sets are explicit and exhaustive, and an axis with no role is a refusal.
- **Support channel** (`T1-03`). Every cell carries the number of samples behind it, as its own channel with its own mapping and legend, computed in the same pass as the reduction.
- **Uncertainty channel, independently mapped** (`T1-04`). Value, uncertainty and support are three channels with three mappings, three ranges and three units, each switchable on its own. Never one colour with a blur.
- **Uncertainty propagated through the reduction** (`T1-05`). A cell's sigma is the sigma of the operator applied to the samples, not the sigma of one sample: analytic where the operator is linear, Monte Carlo with a recorded seed and draw count where it is not.

**Declaration**

- **Caption block printed on the figure** (`T1-06`). Dataset name and hash, axes and units, coordinates held fixed, the operator and collapsed axis with per-cell counts, isovalue and shell width, colour mappings with ranges and units, the camera, and the build commit. Export refuses if any field is empty.
- **Units on every axis and in the caption** (`T1-11`).
- **Value and operator named in the colour bar title** (`T1-19`).
- **Text in the figure is generated, never typed** (`T1-24`). Every string on a figure comes from the scene, so a caption cannot claim something the run did not do.

**Outputs**

- **CSV export of the reduced grid from the same scene** (`T1-07`). One row per drawn sample, generated from the same manifest as the image.
- **Scene file that reproduces the view** (`T1-09`). The manifest is the source of truth.
- **Headless export and native window from one scene** (`T1-15`). The same scene renders in the window or to a file with no window.
- **Triple output** (`T1-22`). Image, CSV and scene carry one hash.

**Integrity**

- **Deterministic scene hash** (`T1-08`). Same dataset hash plus same parameters gives bit-identical buffers and a byte-identical manifest once the build field is removed.
- **Dataset metadata validated on load** (`T1-20`). No metadata, no ingest: it refuses and names the missing fields.
- **Refusal of duplicate coordinates and colliding cells** (`T1-21`). Repeated measurements at identical coordinates are counted, never collapsed. De-duplication is an explicit operation with a declared rule.
- **Read-back verification verb** (`T1-23`). `deixis verify` recomputes the identity and the render hash and reports them separately.

**Display**

- **Refusal to draw an unsupported cell** (`T1-10`). Missing, non-finite and below-detection values are an explicit missing state, counted, never coerced to zero.
- **Perceptually uniform, colour-vision-safe colormaps only** (`T1-12`). Rainbow, jet and HSV-cycle are banned from the code and from every preset.
- **Second and third legends with their own scales** (`T1-13`).
- **Level set with the level named on the figure** (`T1-14`). Marching cubes on a rectilinear grid, reporting the isovalue, the component count and the positional spread. A level set of a field with uncertainty is a shell, not a surface, and is drawn as one.
- **Small multiples over a parameter** (`T1-17`) and **panel strip stating the fixed value and its N** (`T1-18`).

**Interface**

- **CLI with explicit flags and explicit refusals** (`T1-16`). No verb guesses a default that changes the meaning of a figure.

## The rules that define it

- No dimension counting anywhere, in code, captions, docs or filenames. The only permitted count is how many axes a dataset has, followed by which of them the view shows.
- A slider is labelled *held fixed at value*. It is never called an axis.
- Measurement figures are orthographic by default. A perspective render is allowed only when labelled as such.
- Missing, non-finite and below-detection values are drawn as an explicit missing state and counted, never coerced to zero.
- Determinism stated exactly: same dataset hash plus same parameters gives bit-identical buffers and a byte-identical manifest once the build field is removed.
- Every operation names the axes it consumes and the axes it leaves. Nothing infers that from array shape.
- No silent resampling, and read-only against the input dataset.
- The manifest is the source of truth. A figure that cannot be regenerated from its manifest and its dataset is not valid.
- Colour is not decoration: perceptually uniform maps only.
- Repeated measurements at identical coordinates are counted, never collapsed.

## Data

A dataset is a directory holding one data file and one `dataset.json` (`format: deixis.dataset/1`) that names every column, its unit and its role. Three shapes are accepted:

- a measurement table: CSV, TSV, Parquet
- a dense tensor: NPY, NPZ, Zarr, with named axes
- a point set with per-point scalars

Channels: `value` is required, `uncertainty` and `support` are optional and must be declared to be used. If a dataset declares no uncertainty, propagation is refused and the caption says positions are nominal only. No sigma is ever invented.

## Architecture

Deixis is a Rust (`1.100.1`) workspace organized into five crates plus an offline Python reference oracle:

| Crate / Dir | Role |
|---|---|
| `crates/deixis-core` | Dataset ingestion (CSV, Parquet, NPY, ASCII PLY), `slice`, `project`, `levelset` (marching cubes + `Mesh::to_obj`), `colormap`, `cvd`, `caption`, `scene` (`12.2` manifest, canonical SHA-256, DOT/Mermaid/BibTeX), `export` (`ingest_to_scene`, `project_to_scene`), and `lean` export. |
| `crates/deixis-render` | Deterministic PNG rasterizer, SVG vector exporter (with RDF/Dublin-Core `<metadata>`), PDF vector exporter, and 3D level-set mesh/contour rasterizer (`mesh3d` + `rasterize_mesh_3d_orbit`). |
| `crates/deixis-app` | Native `winit` + `wgpu` + `egui` GUI (`Session`, `Command`, `draw_ui`, `run_window`, `letterboxed_plot_rect`, `Settings`, `About`, `scene.json` Inspector). |
| `crates/deixis-cli` | Standalone `deixis` binary exposing all pipeline, export, verification, and inspection verbs. |
| `crates/xtask` | Gate runner (`gate-report 1..9`, `gate-report render`, `gate-report A8`, `lint` + `CL-15` matrix recount). |
| `tools/oracle/` | Offline Python + NumPy reference oracles used only by `xtask` gates (`make oracle`). |

## Provenance, CLI & GUI Features

- **Provenance & Verification (`deixis-core`)**:
  - `12.2` `scene.json` schema (`24` fields) with canonical sorted-key serialization, `identity_sha256`, `render_sha256`, and `arrays.table_sha256` (3-state `deixis verify`: `verified | skipped | absent`, `E_VERIFY_TABLE_MISMATCH` exit `8`).
  - `prng_seed` + explicit `stochastic` / `stochastic_declared_by` gate (refuses seedless stochastic export; distinguishes attributed vs unattributed non-stochastic declarations).
  - `SelectionStep` (`search_path`), `ChosenBy` (`Hand`, `Otsu`, `Percentile`, `FixedByProtocol`), `FigureFamily::validate_member`, `DeclaredNullResult`, `UpstreamProvenance`, and `is_feature_resolved` (`> 2h`).
  - `Scene::to_dot()`, `Scene::to_mermaid()`, `Scene::to_bibtex()`, and `Mesh::to_obj()`.
- **Additional CLI Verbs (`deixis-cli`)**:
  - `info`, `check`, `validate-meta`, `diff`, `manifest`, `report`, `sign`, `bench`, `peek`, `conflicts`, `verify-paper`, `convert`, `replay`, and `completions`.
- **GUI (`deixis-app`)**:
  - Fixed `1600×1000` letterboxed `CentralPanel` (pan, zoom, 3D orbit, hover coordinate readout + tooltip, `R` reset, `E` export, `1`–`4` mode switch, `Ctrl+K` command palette).
  - Top menu bar (**File**, **View**, **Help → About Deixis**), **Settings** window (`vmin`/`vmax`, `grayscale_preview`, `cvd_preview`, Dark/Light/High-Contrast themes), and **Provenance & Gate Inspector** modal.
  - Live `scene.json` Inspector tab (canonical JSON, Mermaid/DOT provenance graphs, **Copy BibTeX**), **Open Dataset**, **Save Preset** (`preset.json`), **Undo / Redo**, and `session.deixis.jsonl` command logging.

## Feature Matrix (`docs/FEATURE-MATRIX.txt`)

### Core (`T1-01` – `T1-24`)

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

### Advanced (`T2-01` – `T2-40`)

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

## The scene

A scene is a directory, zipped as `.deixis`, holding a JSON manifest, glTF 2.0 meshes, the raw arrays and the table. `identity_sha256` names what was requested, `render_sha256` names what was drawn, and the two together let a reader tell a data change from a renderer change.

## CLI

Twenty-three verbs. Data and stages:

```
deixis ingest <input> --out <scene_dir> [--metadata <dataset.json>] [--hold <axis=value>]... [--force]
deixis slice <input> --out <scene_dir> [--metadata <dataset.json>] [--hold <axis=value>]... [--dedupe <rule>]
deixis project <input> --reduce <axis> --operator <mean|sum|max|min|quantile> [--q <p>] --out <scene_dir>
                       [--metadata <dataset.json>] [--hold <axis=value>]... [--uncertainty <rule>]
                       [--draws <n>] [--seed <n>] [--support-threshold <n>]
deixis export <scene_dir> [--out <path>] [--svg] [--pdf]
deixis view <input> [--metadata <dataset.json>] [--scene-out <scene_dir>]
```

Inspection and verification:

```
deixis info <input> [--metadata <dataset.json>]
deixis check <input> [--metadata <dataset.json>]
deixis peek <input> [--metadata <dataset.json>]
deixis conflicts <input> [--metadata <dataset.json>]
deixis verify <scene_dir> [--render]
deixis diff <scene_a.json> <scene_b.json>
deixis validate-meta <dataset.json>
deixis manifest <dir>
deixis sign <scene.json>
deixis verify-paper <tex_dir>
```

Conversion and batch work:

```
deixis convert <input> <output> [--metadata <dataset.json>]
deixis batch <input> --panel <spec> --panel-values <values> --out <dir> [--metadata <dataset.json>]
deixis replay <log>
deixis watch <input> <out_dir> [--metadata <dataset.json>]
```

Publication and packaging:

```
deixis report <scene_dir> <out.html>
deixis lean <scene_dir> --out <dir>
deixis bench <input> [--metadata <dataset.json>]
deixis completions <shell>
```

`--help` on any verb prints its arguments, and the binary is the authority on them.

## The window

`deixis view` opens a native `winit` + `wgpu` + `egui` window with:

- a fixed `1600x1000` letterboxed `CentralPanel`: pan, zoom, 3D orbit, hover coordinates, `R` to reset, `E` to export, `1` to `4` to switch mode, `Ctrl+K` for the command palette
- a top menu bar (File, View, Help, About Deixis) and a Settings window for `vmin`/`vmax`, grayscale print preview, colour-vision-deficiency simulation, and Dark, Light and High-Contrast themes
- a live `scene.json` Inspector tab with Mermaid and DOT provenance graphs and Copy BibTeX
- level-set mode, with the isovalue driven from the same scene fields the headless path uses

## Provenance

Beyond the two hashes, a scene can carry `prng_seed` with an explicit `stochastic` declaration, a `SelectionStep` search path, `ChosenBy`, `FigureFamily`, `DeclaredNullResult` and `UpstreamProvenance`. The manifest exports provenance graphs as DOT and Mermaid, and the dataset as a BibTeX `@dataset` entry.

## Build and gates

```bash
make oracle   # generate the reference oracles (python3 + numpy)
make gates    # gates 1 to 9, gate-render, lint
make lint     # cargo fmt --check, clippy -D warnings, forbidden-file and claims recount
```

Gate counts as each gate prints them when it passes: 1 `10/10`, 2 `5/5`, 3 `5/5`, 4 `5/5`, 5 `7/7`, 6 `3/3`, 7 `4/4`, 8 `5/5`, 9 `2/2`, render `18/18`.

The advanced stages have their own targets and are run separately:

```bash
make gate-A1 gate-A2 gate-A3 gate-A4 gate-A5 gate-A6 gate-A7 gate-A8
make lean-gate   # A8b, needs Mathlib; records SKIP (offline) when it is unreachable
```

Each gate prints the numbers it compared. A stage is done when its gate prints them, not when the code compiles.

## Status

Stages 1 to 8 and A1 to A8a have code against `docs/BUILD-SPEC-v3.txt`.

The gate suite is under repair, and this section says so rather than quoting it. Gates 1 to 9 and gate-render exist as programs; four of them measure a quantity; several print a constant and return success. The A stage gates print PASS without measuring anything. So a gate printing PASS on this commit is not yet evidence that the stage passed, and none of it should be cited until the repair lands.

The build spec remains the contract. A stage is done when its gate measures it.

## Out of scope for v1

Embeddings presented as projections (t-SNE, UMAP, PCA), volume rendering of a raw field, random function generation and preset galleries, editing data in the viewer, accounts, cloud sync, VR, and any dependency on another local project. This is standalone.

## Stack

Rust, one native binary, opening its own window. wgpu drives the GPU and WGSL does the work on it. No browser, no JavaScript, no Python at runtime: the Python under `tools/oracle/` exists only so the gates can compare the product against something that did not write it. The lint gate fails on any `.js`, `.mjs`, `.cjs`, `.ts`, `.tsx` or `.jsx` file in the tree.

Target machine is an RTX 5060 Ti 16 GB and a Ryzen 5 7600X. No CUDA and no GPU kernels in v1: the GPU is a display device here.

## Name

Deixis. Greek, the pointing function of language. Capitalised in prose, lowercase in code and commands: the package, the CLI and the scene extension are all `deixis`.

A figure names both what was requested (`identity_sha256`) and what was drawn (`render_sha256`), and the two hashes are what let you tell a data change from a renderer change.
