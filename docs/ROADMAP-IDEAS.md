# Deixis — Extended Feature & Roadmap Ideas (1–400)

## 1–50: Core Extensions & High-Value Additions

### Data & Formats (1–10)
1. **HDF5** dataset ingestion (`.h5` / `.hdf5`).
2. **NetCDF-4** / CF-conventions ingestion (`.nc`).
3. **Zarr** chunked array store support.
4. **NumPy `.npz`** multi-array archive support.
5. **Apache Arrow IPC / Feather** zero-copy ingestion.
6. **Streaming / out-of-core CSV** for datasets larger than RAM.
7. **Live file-watch reload** when the underlying dataset changes on disk.
8. **Dataset diffing** (`deixis diff a b`) showing cell-by-cell value and metadata deltas.
9. **Unit conversion** on axes and channels (e.g. `deg` ↔ `rad`, `m` ↔ `mm`).
10. **Coordinate transform expressions** (e.g. log, polar, cylindrical remapping).

### Analysis & Math (11–20)
11. **2D/3D gradient & curl vector fields** computed from scalar grids.
12. **Streamlines & particle advection** through vector fields.
13. **Multi-isovalue nested level sets** with per-shell opacity.
14. **Topological persistence / Morse-Smale critical points** (minima, maxima, saddles).
15. **Histogram & quantile distribution panel** for the active slice/projection.
16. **Spatial autocorrelation / variogram** diagnostics.
17. **Uncertainty-weighted regression / kriging** interpolation.
18. **Anisotropic grid resampling** with user-specified kernel width.
19. **Difference-of-slices** (`slice(A) - slice(B)`) comparison mode.
20. **Principal component / SVD projection** for >3D parameter spaces.

### Rendering & Visualization (21–32)
21. **Contour lines (`isolines`)** overlaid on 2D slices and projections.
22. **Error-bar / uncertainty-band overlays** on 1D/2D cuts.
23. **Small-multiples / trellis grid** across a 3rd or 4th axis.
24. **Custom colormap editor** + diverging/cyclic colormap presets.
25. **Logarithmic & symlog color scales** with matching tick formatters.
26. **Interactive color-range clamping** (`vmin` / `vmax` sliders).
27. **3D wireframe + surface normal shading** toggle in `Mode::Levelset`.
28. **3D bounding-box & axis-triad gizmo** in `CentralPanel`.
29. **Depth-peeling / order-independent transparency** for overlapping shells.
30. **High-DPI / 300–600 DPI raster export** option for print figures.
31. **LaTeX / PGFPlots** vector export backend.
32. **glTF / OBJ / STL** 3D mesh export from `Mode::Levelset`.

### GUI & UX (33–42)
33. **Native OS file-open / save-as dialogs** (e.g. `rfd`).
34. **Drag-and-drop** dataset files onto the window.
35. **Undo / Redo stack** for `Session` commands.
36. **Keyboard shortcuts** (`R` reset, `E` export, `1-4` mode switch, arrow keys for slice stepping).
37. **Animation / sweep playback** (play/pause stepping along a held axis).
38. **Cross-section line-profile tool** (drag a line across `plot_rect` to plot a 1D cut).
39. **Point/cell inspector tooltip** showing exact row index, raw values, and uncertainty.
40. **Bookmarkable camera & hold presets** saved to `scene.json`.
41. **Dark / Light / High-Contrast UI themes** independent of figure canvas.
42. **Split-view comparison** (two scenes side-by-side with linked camera).

### CLI, Automation & Provenance (43–50)
43. **`deixis watch`** daemon that re-exports figures whenever a script updates data.
44. **`deixis report`** generating a multi-figure HTML/PDF summary plate.
45. **Python / C FFI bindings** (`deixis-py` / `libdeixis.so`) for notebook integration.
46. **TOML/YAML batch recipes** with parameterized sweeps.
47. **Signed provenance bundles** (Ed25519 signature over `scene.json` + `render.*` hashes).
48. **CI GitHub Action** running `make gates` on every PR.
49. **Benchmark suite (`criterion`)** tracking slice/marching-cubes/render regressions.
50. **A8b Lean proof CI job** with cached Mathlib oleans.

---

## 51–200: Domain, Numerics, Rendering, UX & Ecosystem

### Data, Ingestion & Storage (51–75)
51. **Parquet predicate pushdown** for fast filtered slice loads.
52. **DuckDB / SQLite** table ingestion.
53. **Apache Iceberg / Delta Lake** versioned table reading.
54. **FITS** astronomical image/table ingestion.
55. **VTK / VTU / VTI** scientific mesh/grid ingestion.
56. **CGNS** CFD dataset ingestion.
57. **OpenFOAM** field directory ingestion.
58. **DICOM / NIfTI** volumetric medical imaging ingestion.
59. **GeoTIFF / Shapefile** geospatial raster/vector ingestion.
60. **LAS / LAZ** LiDAR point-cloud ingestion.
61. **ROS2 bag (`.mcap`)** time-series/spatial ingestion.
62. **Memory-mapped (`mmap`)** zero-copy array backing.
63. **LZ4 / Zstd** transparent compression for scene caches.
64. **S3 / GCS / HTTP** remote dataset streaming with local cache.
65. **Schema inference wizard** for headerless or messy CSVs.
66. **Missing-value imputation** strategies (linear, nearest, flag-only).
67. **Outlier detection & masking** (IQR, Z-score, MAD).
68. **Duplicate-row conflict report** exporting conflicting rows to CSV.
69. **Multi-dataset join / merge** on shared coordinate axes.
70. **Axis-order normalization** (C-order vs Fortran-order).
71. **Precision-preserving `f64` → `f32` quantization audit**.
72. **Synthetic dataset generator** (analytic test functions for benchmarks).
73. **Dataset anonymizer / subsampler** for sharing repros.
74. **Metadata validator & linter** (`deixis validate-meta`).
75. **Automatic SHA-256 manifest** for multi-file datasets.

### Analysis, Numerics & Geometry (76–105)
76. **Laplacian & Hessian** second-order differential operators.
77. **Divergence & vorticity** diagnostics on 2D/3D vector fields.
78. **FTLE / LCS (Lagrangian Coherent Structures)** ridges.
79. **Proper Orthogonal Decomposition (POD)** mode extraction.
80. **Dynamic Mode Decomposition (DMD)** for time-varying grids.
81. **FFT / 2D-3D power spectrum** view.
82. **Wavelet decomposition** & multi-scale filtering.
83. **Radial basis function (RBF)** scattered-to-grid interpolation.
84. **Delaunay triangulation / Voronoi** cell tessellation for scattered points.
85. **Convex hull & alpha-shape** boundary extraction.
86. **Signed distance field (SDF)** computation from arbitrary meshes.
87. **Boolean CSG operations** on level-set meshes (union, intersection, diff).
88. **Mesh decimation / quadric edge collapse** for large isosurfaces.
89. **Taubin / Laplacian mesh smoothing** (non-shrinking).
90. **Surface curvature** (Gaussian & mean) coloring on 3D meshes.
91. **Geodesic distance** computation on extracted level-set surfaces.
92. **Volume & enclosed-mass integration** inside closed level sets.
93. **Flux integral** across arbitrary slice planes.
94. **Confidence-interval contour bands** (mean ± k·σ).
95. **Bootstrap resampling** for non-parametric uncertainty bounds.
96. **Sobol / Morris sensitivity indices** across parameter axes.
97. **Pareto-front extraction** for multi-objective channel trade-offs.
98. **K-means / DBSCAN clustering** in parameter+value space.
99. **Change-point detection** along ordered axes.
100. **Monotonicity & convexity** verification checks on slices.
101. **Dimensionality-reduction (UMAP / t-SNE)** 2D embedding view.
102. **Symbolic regression / polynomial fit** overlay on 1D/2D cuts.
103. **Residual plot** (`observed - fitted`) mode.
104. **Numerical differentiation** with Savitzky-Golay smoothing.
105. **Unit-aware dimensional analysis** checks on derived expressions.

### Rendering, Typography & Export (106–135)
106. **Anti-aliased MSAA** for 3D mesh rasterization.
107. **Ambient occlusion (SSAO)** on 3D level-set surfaces.
108. **Shadow mapping** for 3D depth perception.
109. **MatCap / PBR material** options for 3D meshes.
110. **Clip-plane / cutaway** rendering on 3D meshes.
111. **Volumetric raymarching** mode for 3D scalar fields.
112. **Maximum Intensity Projection (MIP)** volume rendering.
113. **Glyph / quiver arrows** for vector fields.
114. **Line Integral Convolution (LIC)** texture for flow fields.
115. **Hexbin / 2D density** aggregation for dense point clouds.
116. **Violin / box-plot** overlays along discrete axes.
117. **Ternary / simplex plot** mode for 3-component mixtures.
118. **Polar / radar** plot projection.
119. **Smith chart / Nyquist** complex-plane projections.
120. **Dual Y-axis** comparison mode.
121. **Inset zoom-box** (magnified region inside `plot_rect`).
122. **Custom tick formatter** (SI prefixes, scientific, π-multiples, dates).
123. **Minor ticks & subtle gridlines** toggle.
124. **LaTeX math rendering** in axis labels and captions.
125. **Multi-language / UTF-8** font fallback in PNG/SVG/PDF.
126. **CMYK / print-safe PDF** color profile export.
127. **EPS / PostScript** legacy journal export.
128. **WebP / AVIF** lossless raster export.
129. **MP4 / GIF / WebM** sweep animation export.
130. **Interactive HTML/WebGL** self-contained single-file export.
131. **X3D / USDZ** 3D scene export.
132. **Publication journal presets** (Nature, IEEE, APS column widths).
133. **Colorblindness simulator** (Deuteranopia, Protanopia, Tritanopia preview).
134. **Grayscale print preview** toggle.
135. **Watermark / draft-stamp** overlay option.

### GUI, Interaction & Accessibility (136–165)
136. **Multi-tab / multi-document** workspace.
137. **Dockable / detachable** floating panels.
138. **Command palette** (`Ctrl+K`) for all `Command` variants.
139. **Searchable axis & channel filter** for 50+ column datasets.
140. **Slider + fine-tune step buttons** (`-` / `+`) on held axes.
141. **Log-scale drag** option on sliders.
142. **Range-slider** for tolerance windows.
143. **Lasso / box selection** of points in `CentralPanel` to inspect or export subset.
144. **Distance & angle measurement** ruler tool on `plot_rect`.
145. **Annotation pins** (text callouts anchored to data coordinates).
146. **Pin-to-compare** ghost overlay of a previous slice.
147. **Live FPS & render-time** profiler overlay.
148. **HiDPI / fractional scaling** crispness test & toggle.
149. **Touchpad pinch-to-zoom** & two-finger pan gestures.
150. **Gamepad / 3Dconnexion SpaceMouse** orbit support.
151. **Screen-reader / ARIA** accessibility labels.
152. **Customizable keybindings** config file (`~/.config/deixis/keys.toml`).
153. **Recent datasets** menu with pinned favorites.
154. **Crash-recovery autosave** of `Session` state.
155. **In-app gate-status / provenance inspector** modal.
156. **Copy figure to system clipboard** (PNG).
157. **Copy BibTeX / provenance citation** snippet to clipboard.
158. **Side-by-side diff slider** (wipe between two renders).
159. **Status-bar progress bar** for long 256³ marching cubes runs.
160. **Toast notifications** for background export completion.
161. **Collapsible sections** in the left control panel.
162. **Preset layout profiles** (Compact, Presentation, Inspection).
163. **Auto-fit camera** button (`F`) to frame active data.
164. **Axis-lock** modifier (`Shift+drag` for horizontal/vertical-only pan).
165. **Snap-to-grid** cursor readout toggle.

### CLI, Scripting, Ecosystem & CI (166–200)
166. **Shell completions** (`bash`, `zsh`, `fish`, `nushell`) via `clap_complete`.
167. **Man-page generation** (`deixis --man`).
168. **JSON / NDJSON** structured output mode for every CLI verb.
169. **`deixis info`** quick summary of axes, bounds, channels, and SHA-256.
170. **`deixis check`** strict pre-flight dataset & metadata verification.
171. **`deixis convert`** between CSV, Parquet, NPY, and PLY.
172. **`deixis bench`** built-in microbenchmark runner on user hardware.
173. **Lua / Rhai** embedded scripting for custom derived channels.
174. **WASM** build target for browser-based preview.
175. **Jupyter / IPython** magic & inline widget.
176. **R** package wrapper (`deixisR`).
177. **Julia** package wrapper (`Deixis.jl`).
178. **MCP server** mode so AI agents can query/render datasets directly.
179. **gRPC / REST** headless render microservice.
180. **Docker / OCI** minimal distroless container image.
181. **Nix flake** for bit-reproducible builds.
182. **Homebrew / Scoop / AUR** packaging recipes.
183. **Pre-commit hook** verifying `scene.json` / `render.*` hashes in paper repos.
184. **Git LFS / DVC** integration for large dataset pointers.
185. **Zenodo / Figshare** direct deposit bundle exporter.
186. **RO-Crate** research-object packaging.
187. **Fuzzing (`cargo-fuzz`)** targets for CSV, Parquet, PLY, and metadata parsers.
188. **Property-based testing (`proptest`)** for slice/project/marching-cubes invariants.
189. **Mutation testing (`cargo-mutants`)** on `deixis-core`.
190. **ASAN / MSAN / TSAN** sanitizer CI matrix.
191. **Code coverage (`llvm-cov`)** gate with per-crate thresholds.
192. **Binary size & startup-time** tracking in CI.
193. **Deterministic floating-point** cross-arch (`x86_64` vs `aarch64`) parity test.
194. **GPU vs CPU** renderer parity gate (when GPU path is added).
195. **Plugin API** for custom file-format loaders.
196. **Plugin API** for custom colormaps and projections.
197. **Telemetry-free offline guarantee** audit test (strace/seccomp).
198. **Automated changelog** generation from conventional commits.
199. **Release signing** (Cosign / GPG) for prebuilt binaries.
200. **Interactive tutorial / built-in sample gallery** on first launch.

---

## 201–400: Next-Wave Scientific, GPU, Collaboration & Systems Features

### GPU Compute & High-Performance Numerics (201–240)
201. **WGPU compute-shader marching cubes** for 512³+ grids at 60 FPS.
202. **GPU-accelerated bicubic / Lanczos** grid resampling.
203. **SIMD (`std::simd` / AVX2 / NEON)** fast-path for `to_f32` and colormap lookup.
204. **Rayon parallel** tile-based rasterization for 4K/8K exports.
205. **Sparse octree / VDB** storage for mostly-empty 3D/4D volumes.
206. **Adaptive Mesh Refinement (AMR)** grid support.
207. **Unstructured tetrahedral / hexahedral** finite-element mesh support.
208. **Curvilinear / structured-block** CFD grid support.
209. **Spherical & healpix** grid support for climate/astrophysics.
210. **Tensor-train / Tucker** compressed N-D array representation.
211. **Automatic differentiation (forward-mode dual numbers)** on derived channels.
212. **Interval arithmetic** rigorous error-bound propagation through `project` and `slice`.
213. **Arbitrary-precision (`rug` / `dashu`)** reference oracle mode.
214. **GPU histogram & quantile** sketch (DDSketch / t-digest) for billion-row tables.
215. **Out-of-core external merge-sort** for deduplicating huge point clouds.
216. **Spatial R-tree / KD-tree** index persisted alongside `dataset.json`.
217. **Morton / Z-order curve** cache-oblivious grid layout.
218. **Zero-allocation** hot-loop rendering path.
219. **Async background worker pool** so UI never stalls on heavy ingest.
220. **Cancellation tokens** for in-flight slices and level-set extractions.
221. **Incremental level-set updates** when `isovalue` changes by a small delta.
222. **Dual-contouring** sharp-feature-preserving isosurface extraction.
223. **Marching tetrahedra** topological-ambiguity-free alternative.
224. **Surface-net** smoothing for binary/voxelized masks.
225. **Skeletonization / medial-axis** extraction from 3D level sets.
226. **Connected-component labeling** with per-component volume/area table.
227. **Betti-number (β₀, β₁, β₂)** topological summary of extracted meshes.
228. **Ray-mesh intersection** picking on 3D level sets in `CentralPanel`.
229. **2D/3D Poisson** equation solver for field reconstruction.
230. **Helmholtz-Hodge decomposition** (curl-free + divergence-free) for vector fields.
231. **Optimal transport / Wasserstein** distance between two slices.
232. **Kullback-Leibler / Jensen-Shannon** divergence between channel distributions.
233. **Mutual information** matrix across all axes and channels.
234. **Partial correlation** heatmaps.
235. **Autoregressive / ARIMA** forecasting overlay on time axes.
236. **Kalman filter** smoothing along noisy trajectory axes.
237. **Peak-finding (prominence, FWHM)** on 1D/2D slices.
238. **Baseline-subtraction** (rubberband, asymmetric least squares) for spectra.
239. **Deconvolution** (Richardson-Lucy / Wiener) for blurred 2D grids.
240. **Morphological operations** (erode, dilate, open, close) on thresholded masks.

### Advanced Visualization & Cartography (241–280)
241. **Ridgeline (joyplot)** stacked 1D slices across a 2nd axis.
242. **Horizon graph** compact multi-band time-series view.
243. **Parallel coordinates** plot for 5+ dimensional parameter sweeps.
244. **Scatterplot matrix (SPLOM)** for pairwise axis/channel inspection.
245. **Alluvial / Sankey** flow diagram for categorical/discrete transitions.
246. **Chord diagram** for symmetric correlation/interaction matrices.
247. **Treemap / sunburst** for hierarchical metadata/coverage summaries.
248. **Bivariate choropleth / 2-channel** color-mixing legend.
249. **Value-suppressing uncertainty palette (VSUP)** encoding value + σ together.
250. **Stippling / hatching** pattern overlay for high-uncertainty regions.
251. **Broken-axis / scale-break** indicator for outlier-dominated ranges.
252. **Rug plot** ticks along X and Y margins showing sample density.
253. **Marginal histograms / KDE** curves along top and right plot borders.
254. **Annotated callout arrows** pointing to global min/max in `plot_rect`.
255. **Scale bar** in physical units (e.g. `10 mm`) inside `plot_rect`.
256. **North-arrow / orientation triad** for spatial/directional datasets.
257. **Custom figure aspect-ratio** presets (`16:9`, `4:3`, `1:1`, `2:1`).
258. **Multi-panel figure composer** (2x2, 1x3, custom grid) in GUI and SVG/PDF.
259. **Shared colorbar** across multi-panel layouts.
260. **Subfigure labels** (`(a)`, `(b)`, `(c)`, `(d)`) with journal-style typography.
261. **Custom font-family** selector (serif, sans, monospace) for exports.
262. **Transparent background** option for PNG/SVG exports.
263. **Dark-mode figure** export preset for slides/talks.
264. **ASCII / Unicode terminal plot** (`deixis peek`) for SSH sessions.
265. **Braille-dot** high-res terminal preview.
266. **Sixel / Kitty graphics protocol** inline terminal rendering.
267. **VR / OpenXR** stereoscopic inspection of 3D level sets.
268. **Anaglyph (red/cyan)** 3D stereo mode.
269. **Turntable auto-rotate** toggle for 3D demos.
270. **Camera-path keyframe editor** for scripted flythroughs.
271. **Depth-cueing / fog** in 3D mesh rasterizer.
272. **Silhouette / crease-edge** ink outlines on 3D meshes.
273. **Mathematically exact Bézier** contour smoothing in SVG/PDF.
274. **Pattern-fill** accessibility mode for monochrome printing.
275. **Legend position** selector (inside-BL, inside-TR, outside-right, bottom).
276. **Caption template** customization (`caption_template.txt`).
277. **QR-code provenance badge** optional in figure margin linking to `scene.json`.
278. **Embeddable `scene.json` XMP/PNG-tEXt** metadata chunk inside exported PNGs.
279. **PDF/A-1b** archival-compliant PDF export.
280. **SVG `<metadata>`** RDF/Dublin-Core provenance block.

### Collaboration, Provenance & Reproducibility (281–320)
281. **Deterministic PRNG seed** persisted in `scene.json` for every Monte-Carlo run.
282. **Replayable command log** (`session.deixis.jsonl`) to reproduce any GUI session.
283. **`deixis replay`** headless execution of a recorded GUI session.
284. **Collaborative live-cursor** / shared-session over WebRTC/WebSocket.
285. **Read-only "review mode"** locking edits while allowing inspection & comments.
286. **Inline figure review comments** anchored to `(x, y)` coordinates.
287. **Provenance graph (DOT / Mermaid)** export showing dataset → slice → project → render.
288. **SLSA / in-toto** attestation generation for figure builds.
289. **Content-addressed local cache** (`~/.cache/deixis/cas/`) deduplicating scenes.
290. **IPFS / OCI artifact** push/pull for large datasets.
291. **Paper-repo checker** (`deixis verify-paper tex/`) scanning LaTeX `\includegraphics` against `scene.json` hashes.
292. **Automatic LaTeX `\caption{}`** snippet generator from `caption.rs`.
293. **BibTeX `@misc` / `@dataset`** generator with SHA-256 and tool version.
294. **Crossref / DataCite DOI** metadata lookup & embedding.
295. **ORCID** author attribution field in `metadata.json`.
296. **SPDX license** enforcement & propagation into exported figure metadata.
297. **Reproducible environment snapshot** (`rustc`, OS, CPU, SIMD flags) in `scene.json`.
298. **Bitwise-identical render regression** archive across releases.
299. **Automated bisection helper** (`deixis bisect`) for finding which commit changed a hash.
300. **Tamper-evident audit log** for regulated lab/clinical workflows.

### Domain-Specific & Scientific Workflows (321–360)
321. **Acoustics / aeroacoustics** dB / SPL weighting (A, C, Z) and 1/3-octave band aggregation.
322. **CFD** Mach / Reynolds / Cp dimensionless normalizations.
323. **Structural FEA** von Mises stress & principal-strain tensor invariants.
324. **Electrochemistry** Nyquist / Bode / Tafel plot presets.
325. **Spectroscopy** Lorentzian / Gaussian / Voigt peak fitting.
326. **Chromatography** retention-time alignment & peak-area integration.
327. **Mass spectrometry** m/z isotope-pattern overlay.
328. **Genomics / Hi-C** contact-matrix triangular heatmap view.
329. **Neuroscience** EEG/MEG topographic scalp-map projection.
330. **Climate / Meteorology** wind-barb & pressure-isobar overlays.
331. **Oceanography** T-S (Temperature-Salinity) density-contour diagram.
332. **Astrophysics** Hertzsprung-Russell & Aitoff all-sky projection.
333. **Materials science** XRD 2θ peak-indexing & pole-figure projection.
334. **Optics / Photonics** Zemax-style spot-diagram & MTF curve view.
335. **Robotics** workspace reachability & manipulability ellipsoid view.
336. **Control theory** Bode, root-locus, and Lyapunov-levelset views.
337. **Finance / Econometrics** implied-volatility surface & Greeks slice view.
338. **ML / Hyperparameter sweeps** loss-landscape 2D/3D slice & contour view.
339. **Calibration** observed-vs-predicted reliability diagram.
340. **Uncertainty Quantification (UQ)** polynomial-chaos expansion surrogate view.

### Architecture, Extensibility & Developer Experience (361–400)
361. **Stable `deixis-core` C ABI** (`deixis.h`) with `cbindgen`.
362. **WebAssembly + WebGPU** browser demo hosted on GitHub Pages.
363. **Headless `deixis-server`** with Prometheus `/metrics` endpoint.
364. **OpenTelemetry** tracing spans for ingest, slice, marching cubes, and render.
365. **Structured `tracing` logs** with `--log-format json`.
366. **Configurable memory-limit guard** (`--max-memory-mb`) failing cleanly before OOM.
367. **Configurable thread-count** (`--threads`) with deterministic reduction order.
368. **Zero-copy `rkyv` / `bincode`** scene cache serialization.
369. **Watch-mode incremental** `xtask` gate runner (`cargo watch`).
370. **Visual regression diffing** (pixel-diff PNG generator on `R1`–`R17` failure).
371. **Automated screenshotter** for docs & README gallery.
372. **Internationalization (i18n)** for GUI labels (`fluent-rs`).
373. **High-contrast & dyslexic-friendly** UI font option.
374. **Wayland fractional-scaling & X11** automated smoke test (`xvfb-run`).
375. **macOS `.app` bundle & `.dmg`** notarized build.
376. **Windows `.msi` / `.exe`** signed installer with Scoop manifest.
377. **Linux `.AppImage` & Flatpak** manifest.
378. **Cargo-binstall** metadata for fast binary installs.
379. **Crate-level `docs.rs`** examples with embedded SVG previews.
380. **Architecture Decision Records (`docs/adr/`)** documenting key design choices.
381. **User-defined derived-channel** formula bar (`chi_sub * cos(alpha)`).
382. **Custom colormaps** loaded from `.cpt` / `.lut` / JSON files.
383. **Batch PDF-to-multi-page** booklet exporter.
384. **LaTeX Beamer** slide-deck generator from a `batch` manifest.
385. **Automatic outlier-exclusion** provenance note in caption.
386. **Interactive legend** (click to toggle channel visibility).
387. **Interactive tick-density** slider in GUI.
388. **Split-axis** (dual X-axis: raw index + physical unit).
389. **Phase-space** `(x, dx/dt)` trajectory mode.
390. **Poincaré section** slicer for periodic/oscillatory datasets.
391. **Recurrence plot** generator for 1D/2D series.
392. **Bifurcation diagram** sweep renderer.
393. **phase-portrait** vector-field + nullcline overlay.
394. **Sensitivity-ellipse** overlay at selected points.
395. **Live `scene.json` JSON-tree** inspector tab in GUI.
396. **Built-in diff viewer** comparing two `scene.json` files.
397. **Quick-export** hotkey (`Ctrl+S`) to last-used format and directory.
398. **Portable workspace bundle** (`.deixis` zip containing data, metadata, and scene).
399. **Automated dataset citation** checker against `metadata.json`.
400. **Self-updating CLI** (`deixis self-update`) with checksum verification.
