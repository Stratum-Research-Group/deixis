# Deixis — Feature & Roadmap Ideas (Reviewed)

> [!IMPORTANT]
> **Precondition:** Add `.github/workflows/` CI running `make gates` on every PR (`#48` below). Everything else in this roadmap depends on automated gate verification.

---

## 1. On-Thesis Provenance Additions (Highest Priority)

1. ~~**Selection provenance**: Record the session's search path — every parameter set evaluated, in order — in `scene.json`, and state the count in the caption so readers know how many views were tried before the exported one.~~
2. ~~**Parameter-choice provenance**: Add a required `chosen_by` field with an enumerated method (`hand`, `otsu`, `percentile`, `fixed_by_protocol`) to every threshold/isovalue/hold, printed in the caption.~~
3. ~~**Figure families**: Lock colourmap, `vmin`/`vmax`, and axis scales across a paper's figure set; refuse export if a family member disagrees.~~
4. ~~**Resolution adequacy**: Flag level-set features at or below ~`2h` grid spacing as unresolved rather than drawing them as if resolved.~~
5. ~~**Declared null results**: Export a first-class null-result artifact (region, threshold, method, samples examined) when no feature exceeds threshold, closing the file-drawer gap.~~
6. ~~**Upstream provenance inheritance**: Carry the dataset's upstream processing history into `scene.json` and the caption, or explicitly declare it unknown.~~

---

## 2. Data & Formats

7. ~~**HDF5** dataset ingestion (`.h5` / `.hdf5`).~~
8. ~~**NetCDF-4** / CF-conventions ingestion (`.nc`).~~
9. ~~**Apache Arrow IPC / Feather** zero-copy ingestion.~~
10. ~~**Streaming / out-of-core CSV** for datasets larger than RAM.~~
11. ~~**Live file-watch reload** when the underlying dataset changes on disk.~~
12. ~~**Dataset diffing** (`deixis diff a b`) showing cell-by-cell value and metadata deltas.~~
13. ~~**Unit conversion** on axes and channels (e.g. `deg` ↔ `rad`, `m` ↔ `mm`).~~
14. ~~**Coordinate transform expressions** (e.g. log, polar, cylindrical remapping).~~
15. ~~**Parquet predicate pushdown** for fast filtered slice loads.~~
16. ~~**DuckDB / SQLite** table ingestion.~~
17. ~~**Memory-mapped (`mmap`)** zero-copy array backing.~~
18. ~~**Missing-value flagging**: Flag-only rules that leave the original missing state visible and counted (never imputed/hidden).~~
19. ~~**Outlier detection & masking** (IQR, Z-score, MAD) with explicit masked-count reporting.~~
20. ~~**Duplicate-row conflict report** exporting conflicting rows to CSV.~~
21. ~~**Metadata validator & linter** (`deixis validate-meta`).~~
22. ~~**Automatic SHA-256 manifest** for multi-file datasets.~~

---

## 3. Viewer, Rendering & Export

23. ~~**Error-bar / uncertainty-band overlays** on 1D/2D cuts.~~
24. ~~**Small-multiples / trellis grid** across a 3rd or 4th axis.~~
25. ~~**Logarithmic & symlog color scales** with matching tick formatters.~~
26. ~~**Interactive color-range clamping** (`vmin` / `vmax` sliders) within figure-family bounds.~~
27. ~~**Bivariate / 2-channel colour mixing** only when the caption names both variables and the legend shows both axes of the mix.~~
28. ~~**Split-axis** (raw index + physical unit): two scales for one quantity, both labelled (unlike dual Y-axes, which are banned).~~
29. ~~**3D wireframe + surface normal shading** toggle in `Mode::Levelset`.~~
30. ~~**3D bounding-box & axis-triad gizmo** in `CentralPanel`.~~
31. ~~**Depth-peeling / order-independent transparency** for overlapping shells.~~
32. ~~**High-DPI / 300–600 DPI raster export** option for print figures.~~
33. ~~**LaTeX / PGFPlots** vector export backend.~~
34. ~~**glTF / OBJ / STL** 3D mesh export from `Mode::Levelset`.~~
35. ~~**Publication journal presets** (Nature, IEEE, APS column widths).~~
36. ~~**Colorblindness simulator** (Deuteranopia, Protanopia, Tritanopia preview).~~
37. ~~**Grayscale print preview** toggle.~~
38. ~~**Value-suppressing uncertainty palette (VSUP)** encoding value + σ together.~~
39. ~~**Stippling / hatching** pattern overlay for high-uncertainty regions.~~
40. ~~**Embeddable `scene.json` PNG-tEXt** metadata chunk inside exported PNGs.~~
41. ~~**PDF/A-1b** archival-compliant PDF export.~~
42. ~~**SVG `<metadata>`** RDF/Dublin-Core provenance block.~~
43. ~~**Multi-panel figure composer** (2×2, 1×3, custom grid) with **shared colourbar** and **subfigure labels** (`(a)`, `(b)`, `(c)`, `(d)`).~~
44. **Legend position selector** (inside-BL, inside-TR, outside-right, bottom) and **caption templates** (`caption_template.txt`).
45. **Aspect-ratio presets** (`16:9`, `4:3`, `1:1`, `2:1`), **custom font-family** selector, **transparent background**, and **dark-mode** slide export.
46. **Rug plot** ticks, **marginal histograms / KDE**, **min/max callout arrows**, and physical **scale bar** inside `plot_rect`.
47. ~~**Bézier contour smoothing** in SVG/PDF and **terminal plot** (`deixis peek`) for SSH sessions.~~

---

## 3b. Viewer Performance & Level-Set Geometry

- ~~**SIMD fast path** (`std::simd` / AVX2 / NEON) for `to_f32` and colormap lookup, **Rayon parallel** tile rasterization, and **zero-allocation** hot-loop rendering.~~
- ~~**Async background worker pool**, **cancellation tokens**, and **incremental level-set updates** when `isovalue` changes by a small delta.~~
- ~~**Dual contouring**, **marching tetrahedra**, **surface nets**, and **connected-component labeling** with per-component volume/area table.~~

---

## 4. GUI & Interaction

43. **Native OS file-open / save-as dialogs** (`rfd`).
44. ~~**Drag-and-drop** dataset files onto the window.~~
45. ~~**Undo / Redo stack** for `Session` commands.~~
46. ~~**Keyboard shortcuts** (`R` reset, `E` export, `1-4` mode switch, arrow keys for slice stepping).~~
47. **Animation / sweep playback** (play/pause stepping along a held axis).
48. ~~**Cross-section line-profile tool** (drag a line across `plot_rect` to plot a 1D cut).~~
49. ~~**Point/cell inspector tooltip** showing exact row index, raw values, and uncertainty.~~
50. ~~**Bookmarkable camera & hold presets** saved to `scene.json`.~~
51. ~~**Dark / Light / High-Contrast UI themes** independent of figure canvas.~~
52. ~~**Split-view comparison** (two scenes side-by-side with linked camera).~~
53. ~~**Command palette** (`Ctrl+K`) for all `Command` variants.~~
54. ~~**Searchable axis & channel filter** for 50+ column datasets.~~
55. ~~**Copy figure to system clipboard** (PNG) and **copy BibTeX / provenance citation**.~~
56. ~~**In-app gate-status / provenance inspector** modal.~~
57. ~~**LAN-only, account-free** read-only review mode for local lab inspection.~~

---

## 5. CLI, Automation, Provenance & CI

58. ~~**CI GitHub Action** (`.github/workflows/`) running `make gates` on every PR *(precondition)*.~~
59. ~~**`deixis watch`** daemon that re-exports figures whenever a script updates data.~~
60. ~~**`deixis report`** generating a multi-figure HTML/PDF summary plate.~~
61. ~~**Python / C FFI bindings** (`deixis-py` / `libdeixis.so`) for notebook integration.~~
62. ~~**TOML/YAML batch recipes** with parameterized sweeps.~~
63. ~~**Signed provenance bundles** (Ed25519 signature over `scene.json` + `render.*` hashes).~~
64. ~~**Benchmark suite (`criterion`)** tracking slice/marching-cubes/render regressions.~~
65. ~~**A8b Lean proof CI job** with cached Mathlib oleans.~~
66. ~~**Replayable command log** (`session.deixis.jsonl`) and **`deixis replay`** for headless reproduction of any GUI session.~~
67. ~~**Paper-repo checker** (`deixis verify-paper tex/`) scanning LaTeX `\includegraphics` against `scene.json` hashes.~~
68. ~~**Shell completions** (`bash`, `zsh`, `fish`, `nushell`) via `clap_complete`.~~
69. ~~**`deixis info`** quick summary of axes, bounds, channels, and SHA-256.~~
70. ~~**`deixis convert`** between CSV, Parquet, NPY, and PLY.~~
71. ~~**Fuzzing (`cargo-fuzz`)** and **property-based testing (`proptest`)** for parsers and invariants.~~
72. ~~**Telemetry-free offline guarantee** audit test (`strace`/seccomp).~~
73. ~~**Plugin API** for custom file-format loaders (keeping domain-specific numerics/plotting outside the core viewer).~~
