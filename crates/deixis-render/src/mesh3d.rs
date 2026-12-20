use crate::{HEIGHT, PLOT_H, PLOT_W, PLOT_X0, PLOT_Y0, WIDTH};
use deixis_core::levelset::Mesh;

fn normalize3(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l < 1e-12 {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / l, v[1] / l, v[2] / l]
    }
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Rasterize a 3D Mesh with fixed-v1 Lambertian lighting (18.3) and orthographic projection (18.1)
/// into the plot area, returning the number of shaded pixels drawn.
pub fn rasterize_mesh_3d(pixels: &mut [u8], mesh: &Mesh, base_rgb: [u8; 3]) -> usize {
    rasterize_mesh_3d_orbit(pixels, mesh, base_rgb, 0.0, 0.0)
}

/// Rasterize a 3D Mesh with interactive orbit offsets (`orbit_az_rad`, `orbit_el_rad`)
/// added to the fixed-v1 camera azimuth (35 deg) and elevation (25 deg).
pub fn rasterize_mesh_3d_orbit(
    pixels: &mut [u8],
    mesh: &Mesh,
    base_rgb: [u8; 3],
    orbit_az_rad: f64,
    orbit_el_rad: f64,
) -> usize {
    let mut zbuf = vec![f64::INFINITY; (WIDTH * HEIGHT) as usize];
    let az = 35.0_f64.to_radians() + orbit_az_rad;
    let el = (25.0_f64.to_radians() + orbit_el_rad).clamp(-1.4, 1.4);
    let dir = [el.cos() * az.cos(), el.sin(), el.cos() * az.sin()];
    let up = [0.0, 1.0, 0.0];
    let right = normalize3(cross3(up, dir));
    let cam_up = normalize3(cross3(dir, right));

    // fixed-v1 light rig (18.3)
    let lights = [
        (normalize3([-0.4, -0.8, -0.45]), 0.85_f64),
        (normalize3([0.7, -0.2, -0.6]), 0.25_f64),
        (normalize3([0.1, 0.5, 0.85]), 0.15_f64),
    ];
    let ambient = 0.08_f64;

    let mut drawn = 0usize;
    let cx = PLOT_X0 as f64 + (PLOT_W as f64) * 0.5;
    let cy = PLOT_Y0 as f64 + (PLOT_H as f64) * 0.5;
    let scale = (PLOT_H as f64) * 0.7;

    let proj = |p: [f64; 3]| -> (f64, f64, f64) {
        let sx = cx + dot3(p, right) * scale;
        let sy = cy - dot3(p, cam_up) * scale;
        let sz = -dot3(p, dir);
        (sx, sy, sz)
    };

    for &[ia, ib, ic] in &mesh.triangles {
        let pa = mesh.positions[ia as usize];
        let pb = mesh.positions[ib as usize];
        let pc = mesh.positions[ic as usize];
        let ab = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let ac = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
        let n = normalize3(cross3(ab, ac));
        if dot3(n, dir) <= 0.0 {
            continue;
        }
        let mut shade = ambient;
        for &(ldir, intensity) in &lights {
            let neg = [-ldir[0], -ldir[1], -ldir[2]];
            shade += intensity * dot3(n, neg).max(0.0);
        }
        let shade = shade.clamp(0.0, 1.0);
        let rgb = [
            (base_rgb[0] as f64 * shade).round() as u8,
            (base_rgb[1] as f64 * shade).round() as u8,
            (base_rgb[2] as f64 * shade).round() as u8,
        ];

        let (ax, ay, az_v) = proj(pa);
        let (bx, by, bz_v) = proj(pb);
        let (cx_v, cy_v, cz_v) = proj(pc);
        let min_x = ax.min(bx).min(cx_v).floor().max(PLOT_X0 as f64) as i32;
        let max_x = ax
            .max(bx)
            .max(cx_v)
            .ceil()
            .min((PLOT_X0 + PLOT_W - 1) as f64) as i32;
        let min_y = ay.min(by).min(cy_v).floor().max(PLOT_Y0 as f64) as i32;
        let max_y = ay
            .max(by)
            .max(cy_v)
            .ceil()
            .min((PLOT_Y0 + PLOT_H - 1) as f64) as i32;

        let denom = (by - cy_v) * (ax - cx_v) + (cx_v - bx) * (ay - cy_v);
        if denom.abs() < 1e-12 {
            continue;
        }
        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let fx = px as f64 + 0.5;
                let fy = py as f64 + 0.5;
                let w0 = ((by - cy_v) * (fx - cx_v) + (cx_v - bx) * (fy - cy_v)) / denom;
                let w1 = ((cy_v - ay) * (fx - cx_v) + (ax - cx_v) * (fy - cy_v)) / denom;
                let w2 = 1.0 - w0 - w1;
                if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                    let z = w0 * az_v + w1 * bz_v + w2 * cz_v;
                    let idx = (py as u32 * WIDTH + px as u32) as usize;
                    if z < zbuf[idx] {
                        zbuf[idx] = z;
                        let pidx = idx * 4;
                        pixels[pidx] = rgb[0];
                        pixels[pidx + 1] = rgb[1];
                        pixels[pidx + 2] = rgb[2];
                        pixels[pidx + 3] = 255;
                        drawn += 1;
                    }
                }
            }
        }
    }
    // Normal contour edges (18.4): edges shared by front-facing and back-facing triangles
    let mut edge_faces: std::collections::HashMap<(u32, u32), (bool, bool)> =
        std::collections::HashMap::new();
    for &[ia, ib, ic] in &mesh.triangles {
        let pa = mesh.positions[ia as usize];
        let pb = mesh.positions[ib as usize];
        let pc = mesh.positions[ic as usize];
        let ab = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let ac = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
        let front = dot3(normalize3(cross3(ab, ac)), dir) > 0.0;
        for (u, v) in [(ia, ib), (ib, ic), (ic, ia)] {
            let key = if u < v { (u, v) } else { (v, u) };
            let e = edge_faces.entry(key).or_insert((false, false));
            if front {
                e.0 = true;
            } else {
                e.1 = true;
            }
        }
    }
    for ((u, v), (has_front, has_back)) in edge_faces {
        if has_front && has_back {
            let (x0, y0, _) = proj(mesh.positions[u as usize]);
            let (x1, y1, _) = proj(mesh.positions[v as usize]);
            let steps = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
            for s in 0..=steps {
                let t = s as f64 / steps as f64;
                let px = (x0 + t * (x1 - x0)).round() as i32;
                let py = (y0 + t * (y1 - y0)).round() as i32;
                if (PLOT_X0 as i32..(PLOT_X0 + PLOT_W) as i32).contains(&px)
                    && (PLOT_Y0 as i32..(PLOT_Y0 + PLOT_H) as i32).contains(&py)
                {
                    let pidx = (py as u32 * WIDTH + px as u32) as usize * 4;
                    pixels[pidx] = 0x10;
                    pixels[pidx + 1] = 0x10;
                    pixels[pidx + 2] = 0x10;
                    pixels[pidx + 3] = 255;
                }
            }
        }
    }
    drawn
}
