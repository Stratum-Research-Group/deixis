<p align="center">
  <img src="assets/brand/deixis-lockup.png" alt="Deixis, Stratum Research Group" width="700" />
</p>

# Deixis

**Scientific Multi-Variable Measurement Viewer with Explicit Provenance**  
*Developed and maintained by **Stratum Research Group**.*

[![Data](https://img.shields.io/badge/Data-CSV%20%7C%20Parquet%20%7C%20NPY%20%7C%20Zarr-3776AB.svg)](docs/)
[![Determinism](https://img.shields.io/badge/Determinism-Manifest--Verified-2ea44f.svg)](docs/)
[![Organization](https://img.shields.io/badge/Owner-Stratum%20Research%20Group-black.svg)](https://github.com/Stratum-Research-Group/deixis)

---

## Overview

A viewer for real measurements in many variables, which states on every figure exactly what it did to the data.

*Deixis* is the pointing function of language: the words whose reference depends on context. That is this tool's whole job, to point at which coordinates are held and which are shown, so that nothing in a figure is read as something it is not.

## Why this exists

We built Deixis after looking at a lot of toy visualisers that call themselves plotters of high-dimensional functions. They are fun, they are quick to pick up, and they share one shape: you type an expression, it returns a position and a colour per vertex, and the page presents the count of inputs plus outputs as a dimension count.

That count is not a dimension count. A slider is a constant, not an axis. A colour is not a coordinate. Every picture a tool like that makes is a slice, and none of them say so. A viewer that hides which coordinates it collapsed will manufacture structure that is not in the data, and a reader has no way to tell.

That is the gap we saw: there is no scientific version of that app. Something as immediate to use, but which ingests real measurements, declares on the figure what it held fixed and what it showed, and puts the table beside the image so a reader can check the picture without running the tool. Deixis is that.

## What v1 does

1. **Ingests real data**, in three shapes: a measurement table (CSV/TSV/Parquet), a dense tensor (NPY/NPZ/Zarr) with named axes, or a point set with per-point scalars. Each arrives with metadata saying what every column is. No metadata, no ingest: it refuses and names the missing fields.
2. **Separates slicing from projection**, with different maths, different verbs and different captions. A slice holds a coordinate at a value and keeps the rows. A projection drops an axis with a declared reduction operator and is many-to-one. There is no default operator: a projection without a declared reduction raises.
3. **Carries reliability in the colour channels**: value, uncertainty, and support, each from its own column, each independently mappable and switchable. Colour never carries a coordinate.
4. **Propagates uncertainty** through the operations that follow, not just into a colour. Projected values carry intervals. A level set of a field with uncertainty is a shell, not a surface, and is drawn as one. If the dataset declares no uncertainty, propagation is refused and the caption says positions are nominal only. No sigma is ever invented.
5. **Extracts level sets** by marching cubes on a rectilinear grid, reporting the isovalue, the component count and the positional spread.
6. **Renders meshes that read as shapes**, shaded and depth-sorted, with the camera named in the caption.
7. **Declares itself on the figure**: dataset name and hash, axes and units, coordinates held fixed, the reduction operator and collapsed axis with per-cell counts, isovalue and shell width, colour mappings with ranges and units, the camera, and the build commit. Export refuses if any field is empty.
8. **Emits the table behind the view**: every export writes a CSV beside its image, generated from the same manifest, one row per drawn sample. The figure and its table are one object.

## The rules that define it

- No dimension counting anywhere, in code, captions, docs or filenames. The only permitted count is how many axes a dataset has, followed by which of them the view shows.
- A slider is labelled *held fixed at value*. It is never called an axis.
- Measurement figures are orthographic by default. A perspective render is allowed only when labelled as such.
- Missing, non-finite and below-detection values are drawn as an explicit missing state and counted, never coerced to zero.
- Determinism stated exactly: same dataset hash plus same parameters gives bit-identical buffers and a byte-identical manifest once the build field is removed. `deixis verify` recomputes both and reports them separately.
- Every operation names the axes it consumes and the axes it leaves. Nothing infers that from array shape.
- No silent resampling, and read-only against the input dataset.
- The manifest is the source of truth. A figure that cannot be regenerated from its manifest and its dataset is not valid.
- Colour is not decoration: perceptually uniform maps only. Rainbow, jet and HSV-cycle are banned from the code and from every preset, because they manufacture structure that is not in the data.
- Repeated measurements at identical coordinates are counted, never collapsed. De-duplication is an explicit operation with a declared rule.

## Out of scope for v1

Embeddings presented as projections (t-SNE, UMAP, PCA), volume rendering of a raw field, random function generation and preset galleries, editing data in the viewer, accounts, cloud sync, VR, and any dependency on another local project. This is standalone.

## Stack

Rust, one native binary, opening its own window. wgpu drives the GPU and WGSL does the work on it. No browser, no JavaScript, no Python at runtime: the Python under `tools/oracle/` exists only so the gates can compare the product against something that did not write it. The CLI has seven verbs, two of which are machinery rather than stages. The scene format is a directory zipped as `.deixis`, holding a JSON manifest, glTF 2.0 meshes, the raw arrays, and the table.

Target machine is an RTX 5060 Ti 16 GB and a Ryzen 5 7600X. No CUDA and no GPU kernels in v1: the GPU is a display device here.

## Status

**Implemented & gated** against `docs/BUILD-SPEC-v3.txt` (`rustc 1.100.1`):
- **Core & Advanced**: Stages `1`–`8` and `A1`–`A8a` implemented (`A8b` `lake build` is recorded as `SKIP (offline)` in `CL-13` when Mathlib is unreachable).
- **Renderers**: Deterministic PNG rasterizer, SVG vector export (with RDF/Dublin-Core `<metadata>`), PDF vector export, and 3D level-set mesh + contour rasterizer (`mesh3d`).
- **Provenance**: `identity_sha256`, `render_sha256`, `prng_seed` + explicit `stochastic` declaration gate, `SelectionStep` search path, `ChosenBy`, `FigureFamily`, `DeclaredNullResult`, `UpstreamProvenance`, DOT/Mermaid provenance graphs, and BibTeX `@dataset` export.
- **Gates**: `make gates` passes Gates `1`–`9`, `gate-render` (`18/18`), and `make lint` (`cargo fmt --check`, `cargo clippy -- -D warnings`, forbidden-term & `CL-15` recount).

## Build & Gates

```bash
# Generate reference oracles (requires python3 + numpy) and run all gates
make oracle
make gates
```

## CLI

```bash
deixis ingest <input> --metadata <meta.json> --out <scene_dir>
deixis slice <input> --metadata <meta.json> --hold <axis=val> --out <scene_dir>
deixis project <input> --metadata <meta.json> --axis <name> --op <mean|max|min> --out <scene_dir>
deixis levelset <input> --metadata <meta.json> --isovalue <val> --out <scene_dir>
deixis export <scene_dir> --png <out.png> --svg <out.svg> --pdf <out.pdf>
deixis verify <scene_dir> --render
deixis view <input> --metadata <meta.json>
deixis info <input> --metadata <meta.json>
deixis check <input> --metadata <meta.json>
deixis validate-meta <meta.json>
deixis diff <scene_a.json> <scene_b.json>
deixis manifest <dir>
deixis report <scene_dir> <out.html>
deixis sign <scene.json>
deixis bench <input> --metadata <meta.json>
deixis completions <shell>
```

## GUI

`deixis view` opens a native `winit` + `wgpu` + `egui` window with:
- Fixed `1600×1000` letterboxed `CentralPanel` (pan, zoom, 3D orbit, hover coordinates, `R` reset, `E` export, `1`–`4` mode switch, `Ctrl+K` command palette)
- Top menu bar (**File**, **View**, **Help → About Deixis**) and **Settings** window (`vmin`/`vmax`, grayscale print preview, CVD simulation, Dark/Light/High-Contrast themes)
- Live `scene.json` Inspector tab with Mermaid/DOT provenance graphs and **Copy BibTeX**

## Name

Deixis. Greek, the pointing function of language. Capitalised in prose, lowercase in code and commands: the package, the CLI and the scene extension are all `deixis`.

A figure names both what was requested (`identity_sha256`) and what was drawn (`render_sha256`), and the two hashes are what let you tell a data change from a renderer change.
