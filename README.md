<p align="center">
  <img src="assets/brand/deixis-lockup-light-on-dark.png#gh-dark-mode-only" alt="Deixis, Stratum Research Group" width="700" />
  <img src="assets/brand/deixis-lockup-dark-on-light.png#gh-light-mode-only" alt="Deixis, Stratum Research Group" width="700" />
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

TypeScript and three.js on WebGL2 for the front end, served as a static page. Python 3.11 with FastAPI, numpy, scipy, scikit-image, pyarrow and zarr behind it. Five CLI verbs, one per stage: `ingest`, `slice`, `project`, `levelset`, `serve`. The scene format is a directory zipped as `.deixis`, holding a JSON manifest, glTF 2.0 meshes, the raw arrays, and the table.

Target machine is an RTX 5060 Ti 16 GB and a Ryzen 5 7600X. No CUDA and no GPU kernels in v1: the GPU is a display device here.

## Status

Specification complete, implementation not started. The build spec is `docs/BUILD-SPEC-v1.txt` and it is the contract: five stages, each with a gate that prints the numbers it compared, and nothing proceeds on a stage that has not passed.

## Name

Deixis. Greek, the pointing function of language. Capitalised in prose, lowercase in code and commands: the package, the CLI and the scene extension are all `deixis`.
