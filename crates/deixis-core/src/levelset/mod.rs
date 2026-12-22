use crate::error::{Error, ErrorCode, Result};
use crate::grid::Grid;
use crate::normal::normal_from_u32;
use crate::rng::Rng;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
pub struct Mesh {
    pub positions: Vec<[f64; 3]>,
    pub normals: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    pub edges: Vec<[u32; 2]>,
}

#[derive(Debug, Clone)]
pub struct ShellView {
    pub lower_triangles: usize,
    pub upper_triangles: usize,
    pub median_spread: f64,
    pub p05_spread: f64,
    pub p95_spread: f64,
    pub draws: u32,
    pub seed: u64,
}

#[derive(Debug, Clone)]
pub struct LevelsetView {
    pub mesh: Mesh,
    pub components: u32,
    pub closed: bool,
    pub area: f64,
    pub blocked_cells: u32,
    pub shell: Option<ShellView>,
}

// 6 tetrahedra partitioning the unit cube, sharing the diagonal (0, 6).
const TETS: [[usize; 4]; 6] = [
    [0, 5, 1, 6],
    [0, 1, 2, 6],
    [0, 2, 3, 6],
    [0, 3, 7, 6],
    [0, 7, 4, 6],
    [0, 4, 5, 6],
];

pub fn marching_cubes(grid: &Grid, coords: [&[f64]; 3], iso: f64) -> Result<Mesh> {
    if grid.shape.len() != 3 {
        return Err(Error::new(
            ErrorCode::ELevelsetNotGrid,
            "marching_cubes requires a 3-axis Grid",
        ));
    }
    let [nx, ny, nz] = [grid.shape[0], grid.shape[1], grid.shape[2]];
    let [sx, sy, sz] = [grid.strides[0], grid.strides[1], grid.strides[2]];

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut triangles = Vec::new();
    let mut vertex_map: HashMap<(u64, u64), u32> = HashMap::new();

    let mut get_vert = |g0: u64, g1: u64, p0: [f64; 3], p1: [f64; 3], v0: f64, v1: f64| -> u32 {
        let key = if g0 < g1 { (g0, g1) } else { (g1, g0) };
        if let Some(&id) = vertex_map.get(&key) {
            return id;
        }
        let denom = v1 - v0;
        let t = if denom.abs() < 1e-30 {
            0.5
        } else {
            ((iso - v0) / denom).clamp(0.0, 1.0)
        };
        let pos = [
            p0[0] + t * (p1[0] - p0[0]),
            p0[1] + t * (p1[1] - p0[1]),
            p0[2] + t * (p1[2] - p0[2]),
        ];
        let id = positions.len() as u32;
        positions.push(pos);
        normals.push([0.0, 0.0, 1.0]);
        vertex_map.insert(key, id);
        id
    };

    let data = &grid.data;
    for ix in 0..(nx - 1) {
        let base_x0 = ix * sx;
        let base_x1 = base_x0 + sx;
        for iy in 0..(ny - 1) {
            let base_00 = base_x0 + iy * sy;
            let base_10 = base_x1 + iy * sy;
            let base_11 = base_10 + sy;
            let base_01 = base_00 + sy;
            for iz in 0..(nz - 1) {
                let z0 = iz * sz;
                let z1 = z0 + sz;
                let cg = [
                    base_00 + z0,
                    base_10 + z0,
                    base_11 + z0,
                    base_01 + z0,
                    base_00 + z1,
                    base_10 + z1,
                    base_11 + z1,
                    base_01 + z1,
                ];
                let cv = [
                    data[cg[0]],
                    data[cg[1]],
                    data[cg[2]],
                    data[cg[3]],
                    data[cg[4]],
                    data[cg[5]],
                    data[cg[6]],
                    data[cg[7]],
                ];
                let mut mask = 0_u8;
                if cv[0] >= iso {
                    mask |= 1 << 0;
                }
                if cv[1] >= iso {
                    mask |= 1 << 1;
                }
                if cv[2] >= iso {
                    mask |= 1 << 2;
                }
                if cv[3] >= iso {
                    mask |= 1 << 3;
                }
                if cv[4] >= iso {
                    mask |= 1 << 4;
                }
                if cv[5] >= iso {
                    mask |= 1 << 5;
                }
                if cv[6] >= iso {
                    mask |= 1 << 6;
                }
                if cv[7] >= iso {
                    mask |= 1 << 7;
                }
                if mask == 0 || mask == 0xFF {
                    continue;
                }

                let cg = [
                    cg[0] as u64,
                    cg[1] as u64,
                    cg[2] as u64,
                    cg[3] as u64,
                    cg[4] as u64,
                    cg[5] as u64,
                    cg[6] as u64,
                    cg[7] as u64,
                ];
                let x0 = coords[0][ix];
                let x1 = coords[0][ix + 1];
                let y0 = coords[1][iy];
                let y1 = coords[1][iy + 1];
                let zz0 = coords[2][iz];
                let zz1 = coords[2][iz + 1];
                let cp = [
                    [x0, y0, zz0],
                    [x1, y0, zz0],
                    [x1, y1, zz0],
                    [x0, y1, zz0],
                    [x0, y0, zz1],
                    [x1, y0, zz1],
                    [x1, y1, zz1],
                    [x0, y1, zz1],
                ];

                for tet in &TETS {
                    let mut inside = [0_usize; 4];
                    let mut outside = [0_usize; 4];
                    let mut nin = 0;
                    let mut nout = 0;
                    for &c in tet {
                        if cv[c] >= iso {
                            inside[nin] = c;
                            nin += 1;
                        } else {
                            outside[nout] = c;
                            nout += 1;
                        }
                    }
                    match nin {
                        0 | 4 => {}
                        1 => {
                            let a = inside[0];
                            let b = outside[0];
                            let c = outside[1];
                            let d = outside[2];
                            let v0 = get_vert(cg[a], cg[b], cp[a], cp[b], cv[a], cv[b]);
                            let v1 = get_vert(cg[a], cg[c], cp[a], cp[c], cv[a], cv[c]);
                            let v2 = get_vert(cg[a], cg[d], cp[a], cp[d], cv[a], cv[d]);
                            if v0 != v1 && v1 != v2 && v0 != v2 {
                                triangles.push([v0, v1, v2]);
                            }
                        }
                        3 => {
                            let a = outside[0];
                            let b = inside[0];
                            let c = inside[1];
                            let d = inside[2];
                            let v0 = get_vert(cg[a], cg[b], cp[a], cp[b], cv[a], cv[b]);
                            let v1 = get_vert(cg[a], cg[c], cp[a], cp[c], cv[a], cv[c]);
                            let v2 = get_vert(cg[a], cg[d], cp[a], cp[d], cv[a], cv[d]);
                            if v0 != v1 && v1 != v2 && v0 != v2 {
                                triangles.push([v0, v2, v1]);
                            }
                        }
                        2 => {
                            let a = inside[0];
                            let b = inside[1];
                            let c = outside[0];
                            let d = outside[1];
                            let v00 = get_vert(cg[a], cg[c], cp[a], cp[c], cv[a], cv[c]);
                            let v01 = get_vert(cg[a], cg[d], cp[a], cp[d], cv[a], cv[d]);
                            let v10 = get_vert(cg[b], cg[c], cp[b], cp[c], cv[b], cv[c]);
                            let v11 = get_vert(cg[b], cg[d], cp[b], cp[d], cv[b], cv[d]);
                            if v00 != v01 && v01 != v11 && v00 != v11 {
                                triangles.push([v00, v01, v11]);
                            }
                            if v00 != v11 && v11 != v10 && v00 != v10 {
                                triangles.push([v00, v11, v10]);
                            }
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
    }

    if triangles.is_empty() {
        let min_v = grid.data.iter().copied().fold(f64::INFINITY, f64::min);
        let max_v = grid.data.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        return Err(Error::new(
            ErrorCode::ELevelsetEmpty,
            format!("no crossing at isovalue {iso} (field min {min_v}, max {max_v})"),
        ));
    }

    Ok(Mesh {
        positions,
        normals,
        triangles,
        edges: Vec::new(),
    })
}

pub fn components(mesh: &Mesh) -> u32 {
    let n = mesh.positions.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for &[a, b, c] in &mesh.triangles {
        let ra = find(&mut parent, a as usize);
        let rb = find(&mut parent, b as usize);
        if ra != rb {
            parent[rb] = ra;
        }
        let rc = find(&mut parent, c as usize);
        if ra != rc {
            parent[rc] = ra;
        }
    }
    let mut roots = std::collections::HashSet::new();
    for &[a, _, _] in &mesh.triangles {
        roots.insert(find(&mut parent, a as usize));
    }
    roots.len() as u32
}

pub fn is_closed(mesh: &Mesh) -> bool {
    let mut edge_counts: HashMap<(u32, u32), u32> = HashMap::new();
    for &[a, b, c] in &mesh.triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            let key = if u < v { (u, v) } else { (v, u) };
            *edge_counts.entry(key).or_insert(0) += 1;
        }
    }
    !edge_counts.is_empty() && edge_counts.values().all(|&c| c == 2)
}

pub fn area(mesh: &Mesh) -> f64 {
    let mut total = 0.0_f64;
    for &[ia, ib, ic] in &mesh.triangles {
        let a = mesh.positions[ia as usize];
        let b = mesh.positions[ib as usize];
        let c = mesh.positions[ic as usize];
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cross = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        total += 0.5 * (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    }
    total
}

pub fn shell(
    grid: &Grid,
    sigma: &Grid,
    coords: [&[f64]; 3],
    iso: f64,
    k: f64,
    draws: u32,
    seed: u64,
) -> Result<ShellView> {
    let nominal = marching_cubes(grid, coords, iso)?;
    let sigma_eff =
        (sigma.data.iter().map(|s| s * s).sum::<f64>() / (sigma.data.len() as f64)).sqrt();
    let lower = marching_cubes(grid, coords, iso - k * sigma_eff)?;
    let upper = marching_cubes(grid, coords, iso + k * sigma_eff)?;

    if sigma_eff == 0.0 {
        return Ok(ShellView {
            lower_triangles: lower.triangles.len(),
            upper_triangles: upper.triangles.len(),
            median_spread: 0.0,
            p05_spread: 0.0,
            p95_spread: 0.0,
            draws,
            seed,
        });
    }

    let step = (nominal.positions.len() / 200).max(1);
    let sampled: Vec<[f64; 3]> = nominal.positions.iter().step_by(step).copied().collect();
    let mut per_vertex_dists = vec![Vec::with_capacity(draws as usize); sampled.len()];

    let mut noisy = grid.clone();
    let mut rng = Rng::for_cell(seed, 0);
    for _ in 0..draws {
        for (idx, (&v, &s)) in grid.data.iter().zip(sigma.data.iter()).enumerate() {
            noisy.data[idx] = v + s * normal_from_u32(rng.next_u32());
        }
        if let Ok(m) = marching_cubes(&noisy, coords, iso) {
            for (vi, &p) in sampled.iter().enumerate() {
                let mut best = f64::INFINITY;
                for &q in &m.positions {
                    let dx = p[0] - q[0];
                    let dy = p[1] - q[1];
                    let dz = p[2] - q[2];
                    let d2 = dx * dx + dy * dy + dz * dz;
                    if d2 < best {
                        best = d2;
                    }
                }
                per_vertex_dists[vi].push(best.sqrt());
            }
        }
    }

    let mut vertex_medians = Vec::with_capacity(sampled.len());
    for mut dv in per_vertex_dists {
        if !dv.is_empty() {
            dv.sort_by(f64::total_cmp);
            vertex_medians.push(dv[dv.len() / 2]);
        }
    }
    vertex_medians.sort_by(f64::total_cmp);
    let n = vertex_medians.len();
    Ok(ShellView {
        lower_triangles: lower.triangles.len(),
        upper_triangles: upper.triangles.len(),
        median_spread: vertex_medians[n / 2],
        p05_spread: vertex_medians[(n * 5) / 100],
        p95_spread: vertex_medians[(n * 95) / 100],
        draws,
        seed,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResampleMethod {
    Nearest,
    Linear,
    Conservative,
}

pub fn resample_points(
    pts: &[[f64; 3]],
    vals: &[f64],
    n: usize,
    bounds: ([f64; 3], [f64; 3]),
    method: ResampleMethod,
) -> Result<(Grid, Vec<u32>)> {
    let total = n * n * n;
    let mut data = vec![f64::NAN; total];
    let mut counts = vec![0_u32; total];
    let [lo, hi] = [bounds.0, bounds.1];

    match method {
        ResampleMethod::Nearest | ResampleMethod::Conservative => {
            let mut sums = vec![0.0_f64; total];
            for (p, &v) in pts.iter().zip(vals.iter()) {
                let ix = (((p[0] - lo[0]) / (hi[0] - lo[0])) * ((n - 1) as f64))
                    .round()
                    .clamp(0.0, (n - 1) as f64) as usize;
                let iy = (((p[1] - lo[1]) / (hi[1] - lo[1])) * ((n - 1) as f64))
                    .round()
                    .clamp(0.0, (n - 1) as f64) as usize;
                let iz = (((p[2] - lo[2]) / (hi[2] - lo[2])) * ((n - 1) as f64))
                    .round()
                    .clamp(0.0, (n - 1) as f64) as usize;
                let idx = (ix * n + iy) * n + iz;
                sums[idx] += v;
                counts[idx] += 1;
            }
            for i in 0..total {
                if counts[i] > 0 {
                    data[i] = sums[i] / (counts[i] as f64);
                }
            }
        }
        ResampleMethod::Linear => {
            let mut cell_map: BTreeMap<usize, Vec<(f64, f64)>> = BTreeMap::new();
            for (p, &v) in pts.iter().zip(vals.iter()) {
                let ix = (((p[0] - lo[0]) / (hi[0] - lo[0])) * ((n - 1) as f64))
                    .round()
                    .clamp(0.0, (n - 1) as f64) as usize;
                let iy = (((p[1] - lo[1]) / (hi[1] - lo[1])) * ((n - 1) as f64))
                    .round()
                    .clamp(0.0, (n - 1) as f64) as usize;
                let iz = (((p[2] - lo[2]) / (hi[2] - lo[2])) * ((n - 1) as f64))
                    .round()
                    .clamp(0.0, (n - 1) as f64) as usize;
                let idx = (ix * n + iy) * n + iz;
                cell_map.entry(idx).or_default().push((v, 1.0));
                counts[idx] += 1;
            }
            for (idx, list) in cell_map {
                let s: f64 = list.iter().map(|(v, _)| *v).sum();
                data[idx] = s / (list.len() as f64);
            }
        }
    }

    let states = counts.iter().map(|&c| if c > 0 { 0 } else { 1 }).collect();
    let grid = Grid::new(vec![n, n, n], data, states)?;
    Ok((grid, counts))
}

impl Mesh {
    /// Export the 3D level-set mesh in Wavefront OBJ format (#34).
    pub fn to_obj(&self) -> String {
        let mut out = String::new();
        for p in &self.positions {
            out.push_str(&format!("v {} {} {}\n", p[0], p[1], p[2]));
        }
        for t in &self.triangles {
            out.push_str(&format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1));
        }
        out
    }
}
