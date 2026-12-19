//! Built-in fired single-cylinder demo: 86×86 mm, 3000 rpm, AlSi hex piston.

use crate::dataset::{Dataset, EngineSpec, History, ModeShape};
use crate::fe::Material;
use crate::mesh::{Element, ElementType, Mesh};

const R_OUT: f64 = 42.95;
const Y_CROWN: f64 = 32.5;
const Y_UNDER: f64 = 25.3;
const Y_SKIRT: f64 = -31.5;
const PIN_R: f64 = 11.15;

pub fn build_demo() -> Dataset {
    let mesh = build_piston_mesh();
    let modes = build_modes(&mesh);
    let history = build_history(modes.len());
    let mut data = Dataset {
        name: "Demo · 86 mm fired single-cylinder, 4 rev".into(),
        mesh,
        modes,
        history,
        material: Material::default(),
        engine: EngineSpec::default(),
        crown_nodes: Vec::new(),
        skirt_nodes: Vec::new(),
        static_displacement: None,
        static_von_mises: None,
    };
    data.classify_regions();
    data
}

fn build_piston_mesh() -> Mesh {
    let mut mesh = Mesh::default();
    add_crown(&mut mesh);
    add_body(&mut mesh);
    add_boss(&mut mesh, 1.0);
    add_boss(&mut mesh, -1.0);
    mesh
}

fn push_hex(mesh: &mut Mesh, ids: [usize; 8]) {
    mesh.elements.push(Element {
        etype: ElementType::Hex8,
        nodes: ids.to_vec(),
    });
}

/// Square-to-disk crown with a shallow combustion bowl.
fn add_crown(mesh: &mut Mesh) {
    const N: usize = 12;
    const LAYERS: usize = 3;
    let base = mesh.nodes.len();
    let stride = N + 1;
    for iz in 0..=LAYERS {
        let t = iz as f64 / LAYERS as f64;
        for j in 0..=N {
            for i in 0..=N {
                let u = -1.0 + 2.0 * i as f64 / N as f64;
                let v = -1.0 + 2.0 * j as f64 / N as f64;
                let (x, z) = square_to_disk(u, v, R_OUT);
                let r = (x * x + z * z).sqrt();
                let bowl = 1.4 * (1.0 - (r / R_OUT).powi(2)).max(0.0);
                let y_top = Y_CROWN - bowl;
                let y = Y_UNDER + t * (y_top - Y_UNDER);
                mesh.nodes.push([x, y, z]);
            }
        }
    }
    let layer_stride = stride * stride;
    for iz in 0..LAYERS {
        for j in 0..N {
            for i in 0..N {
                let n = |ii: usize, jj: usize, kk: usize| base + kk * layer_stride + jj * stride + ii;
                // Bottom face CCW when viewed from +Y? Use VTK-like order with y as the
                // "vertical" extrusion. Map (x,z,y) so the hex stays right-handed:
                // local ξ along +X, η along +Z, ζ along +Y.
                // ξ along +Z, η along +X, ζ along +Y (right-handed).
                let a = n(i, j, iz);
                let b = n(i, j + 1, iz);
                let c = n(i + 1, j + 1, iz);
                let d = n(i + 1, j, iz);
                let e = n(i, j, iz + 1);
                let f = n(i, j + 1, iz + 1);
                let g = n(i + 1, j + 1, iz + 1);
                let h = n(i + 1, j, iz + 1);
                push_hex(mesh, [a, b, c, d, e, f, g, h]);
            }
        }
    }
}

fn square_to_disk(u: f64, v: f64, radius: f64) -> (f64, f64) {
    // Elliptical grid mapping, square [-1,1]^2 → disk.
    let x = u * (1.0 - 0.5 * v * v).max(0.0).sqrt();
    let z = v * (1.0 - 0.5 * u * u).max(0.0).sqrt();
    (x * radius, z * radius)
}

fn add_body(mesh: &mut Mesh) {
    const NT: usize = 48;
    const NR: usize = 3;
    let stations = body_stations();
    let ny = stations.len() - 1;
    let base = mesh.nodes.len();
    let ring = NT * (NR + 1);
    for (iy, &y) in stations.iter().enumerate() {
        let _ = iy;
        for ir in 0..=NR {
            let s = ir as f64 / NR as f64;
            for it in 0..NT {
                let th = 2.0 * std::f64::consts::PI * it as f64 / NT as f64;
                let r_in = inner_radius(th, y);
                let r_out = outer_radius(y);
                let r = r_in + s * (r_out - r_in);
                mesh.nodes.push([r * th.cos(), y, r * th.sin()]);
            }
        }
    }
    let nid = |it: usize, ir: usize, iy: usize| base + iy * ring + ir * NT + (it % NT);
    for iy in 0..ny {
        for ir in 0..NR {
            for it in 0..NT {
                let a = nid(it, ir, iy);
                let b = nid(it + 1, ir, iy);
                let c = nid(it + 1, ir + 1, iy);
                let d = nid(it, ir + 1, iy);
                let e = nid(it, ir, iy + 1);
                let f = nid(it + 1, ir, iy + 1);
                let g = nid(it + 1, ir + 1, iy + 1);
                let h = nid(it, ir + 1, iy + 1);
                // ξ circumferential, η radial, ζ axial. Check handedness via y.
                push_hex(mesh, [a, b, c, d, e, f, g, h]);
            }
        }
    }
}

fn body_stations() -> Vec<f64> {
    let mut ys = vec![
        Y_SKIRT, -28.0, -24.0, -20.0, -16.0, -12.0, -8.0, -4.0, 0.0, 4.0, 8.0, 11.2, 12.4, 13.6,
        15.4, 16.6, 17.8, 19.6, 20.8, 22.0, 23.6, Y_UNDER,
    ];
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
    ys.dedup_by(|a, b| (*a - *b).abs() < 1.0e-9);
    ys
}

fn outer_radius(y: f64) -> f64 {
    // Three ring grooves below the crown.
    let grooves = [(22.8, 1.35), (18.6, 1.35), (14.4, 1.55)];
    let mut r = R_OUT;
    for (yc, half) in grooves {
        if (y - yc).abs() <= half {
            r = R_OUT - 3.15;
        }
    }
    // Slight skirt relief.
    if y < -8.0 {
        r -= 0.04;
    }
    r
}

fn inner_radius(theta: f64, y: f64) -> f64 {
    let blend = ((y - 4.0) / 6.0).clamp(0.0, 1.0);
    let base = 38.4 * (1.0 - blend) + 31.5 * blend;
    // Pin bosses pull material inward near ±Z (theta = ±π/2).
    let pin_axis = theta.sin().abs(); // 1 on ±Z
    let boss = smoothstep(0.55, 0.88, pin_axis) * smoothstep(-6.0, 2.0, y) * (1.0 - smoothstep(10.0, 16.0, y));
    let r_boss = 16.5;
    (base * (1.0 - boss) + r_boss * boss).min(outer_radius(y) - 1.6)
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Pin boss meshed as a cylindrical O-grid about the wrist-pin axis (Z).
fn add_boss(mesh: &mut Mesh, side: f64) {
    const NP: usize = 28;
    const NR: usize = 3;
    const NZ: usize = 7;
    let z0 = side * 15.2;
    let z1 = side * 40.6;
    let base = mesh.nodes.len();
    let slice = NP * (NR + 1);
    for iz in 0..=NZ {
        let tz = iz as f64 / NZ as f64;
        let z = z0 + tz * (z1 - z0);
        for ir in 0..=NR {
            let s = ir as f64 / NR as f64;
            for ip in 0..NP {
                let phi = 2.0 * std::f64::consts::PI * ip as f64 / NP as f64;
                let r_out = boss_outer_radius(phi, z);
                let r = PIN_R + s * (r_out - PIN_R).max(0.8);
                let x = r * phi.cos();
                let y = r * phi.sin();
                mesh.nodes.push([x, y, z]);
            }
        }
    }
    let nid = |ip: usize, ir: usize, iz: usize| base + iz * slice + ir * NP + (ip % NP);
    for iz in 0..NZ {
        for ir in 0..NR {
            for ip in 0..NP {
                // Build a hex with positive volume. Axis is Z, so order carefully.
                // Reverse circumferential order so ξ × η points with +Z.
                let p00 = nid(ip + 1, ir, iz);
                let p10 = nid(ip, ir, iz);
                let p11 = nid(ip, ir + 1, iz);
                let p01 = nid(ip + 1, ir + 1, iz);
                let q00 = nid(ip + 1, ir, iz + 1);
                let q10 = nid(ip, ir, iz + 1);
                let q11 = nid(ip, ir + 1, iz + 1);
                let q01 = nid(ip + 1, ir + 1, iz + 1);
                if side > 0.0 {
                    push_hex(mesh, [p00, p10, p11, p01, q00, q10, q11, q01]);
                } else {
                    // Reverse extrusion so volume stays positive when z decreases.
                    push_hex(mesh, [q00, q10, q11, q01, p00, p10, p11, p01]);
                }
            }
        }
    }
}

fn boss_outer_radius(phi: f64, z: f64) -> f64 {
    // Stay inside the piston cylinder x^2 + z^2 <= R_OUT^2 and between skirt and crown.
    let xdir = phi.cos();
    let ydir = phi.sin();
    let mut r: f64 = 20.5;
    let half = (R_OUT * R_OUT - z * z).max(1.0).sqrt();
    if xdir.abs() > 1.0e-6 {
        r = r.min(half / xdir.abs());
    }
    if ydir > 1.0e-6 {
        r = r.min((Y_CROWN - 1.2) / ydir);
    } else if ydir < -1.0e-6 {
        r = r.min((Y_SKIRT + 1.0).abs() / ydir.abs());
    }
    r.max(PIN_R + 1.2)
}

fn build_modes(mesh: &Mesh) -> Vec<ModeShape> {
    let specs = [
        ("Axial compression", 9100.0, mode_axial as fn([f64; 3]) -> [f64; 3]),
        ("Crown bending", 6200.0, mode_crown),
        ("Skirt ovalization", 3400.0, mode_skirt),
        ("Pin-boss flexure", 7600.0, mode_pin),
    ];
    specs
        .iter()
        .map(|(name, freq, f)| {
            let mut shape: Vec<[f64; 3]> = mesh.nodes.iter().map(|p| f(*p)).collect();
            normalize_mode(&mut shape);
            ModeShape {
                name: (*name).to_string(),
                frequency_hz: *freq,
                shape,
            }
        })
        .collect()
}

fn normalize_mode(shape: &mut [[f64; 3]]) {
    let mut m: f64 = 0.0;
    for d in shape.iter() {
        m = m.max((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt());
    }
    if m > 1.0e-12 {
        for d in shape.iter_mut() {
            d[0] /= m;
            d[1] /= m;
            d[2] /= m;
        }
    }
}

fn mode_axial(p: [f64; 3]) -> [f64; 3] {
    let t = ((p[1] - Y_SKIRT) / (Y_CROWN - Y_SKIRT)).clamp(0.0, 1.0);
    let uy = -t * t;
    let r = (p[0] * p[0] + p[2] * p[2]).sqrt().max(1.0e-9);
    let ur = 0.18 * t;
    [ur * p[0] / r, uy, ur * p[2] / r]
}

fn mode_crown(p: [f64; 3]) -> [f64; 3] {
    let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
    let radial = (1.0 - (r / R_OUT).powi(2)).max(0.0);
    let axial = ((p[1] - 16.0) / 16.5).clamp(0.0, 1.0);
    let uy = -radial * axial * axial;
    [
        0.06 * p[0] / R_OUT * axial * radial,
        uy,
        0.06 * p[2] / R_OUT * axial * radial,
    ]
}

fn mode_skirt(p: [f64; 3]) -> [f64; 3] {
    let r = (p[0] * p[0] + p[2] * p[2]).sqrt().max(1.0e-9);
    let th = p[2].atan2(p[0]);
    let skirt = (1.0 - ((p[1] + 6.0) / 28.0).clamp(0.0, 1.0)).powf(0.7);
    let oval = (2.0 * th.cos().powi(2) - 1.0) * skirt;
    [oval * p[0] / r, -0.05 * skirt * p[1].signum(), oval * p[2] / r]
}

fn mode_pin(p: [f64; 3]) -> [f64; 3] {
    let boss = (p[2].abs() / 40.0).clamp(0.0, 1.0);
    let near_pin = (1.0 - ((p[0] * p[0] + p[1] * p[1]).sqrt() / 22.0)).clamp(0.0, 1.0);
    let uy = -0.35 * near_pin * boss * p[1].signum().max(0.15);
    let uz = p[2].signum() * boss * (0.55 + 0.45 * near_pin);
    let ux = 0.15 * p[0] / R_OUT * boss;
    [ux, uy, uz]
}

fn build_history(n_modes: usize) -> History {
    let rpm = 3000.0;
    let stroke = 86.0;
    let conrod = 145.0;
    let crank_r = stroke * 0.5;
    let omega = rpm * 2.0 * std::f64::consts::PI / 60.0;
    // 4 revolutions, 1° crank resolution.
    let n = 1441;
    let mut h = History {
        crank_angle_deg: Vec::with_capacity(n),
        time_s: Vec::with_capacity(n),
        piston_pin_y_mm: Vec::with_capacity(n),
        conrod_angle_deg: Vec::with_capacity(n),
        crank_pin_x_mm: Vec::with_capacity(n),
        crank_pin_y_mm: Vec::with_capacity(n),
        modal_amplitudes_mm: Vec::with_capacity(n),
        gas_pressure_mpa: Vec::with_capacity(n),
        bearing_force_n: Vec::with_capacity(n),
        side_force_n: Vec::with_capacity(n),
    };
    let area = std::f64::consts::PI * 43.0 * 43.0; // mm^2
    let mass = 0.385; // kg
    for i in 0..n {
        let deg = i as f64;
        let th = deg.to_radians();
        let t = deg / 360.0 / (rpm / 60.0);
        let s = th.sin();
        let c = th.cos();
        let pin_y = crank_r * c + (conrod * conrod - crank_r * crank_r * s * s).sqrt();
        let beta = (crank_r * s / conrod).asin();
        // Slider-crank acceleration, m/s^2, + toward TDC (up).
        let r = crank_r * 1.0e-3;
        let l = conrod * 1.0e-3;
        let acc = -r * omega * omega * (c + (r / l) * (2.0 * th).cos());
        let p = gas_pressure(deg);
        let f_gas = p * area; // N, downward on the crown when pressure is positive gauge-like
        let f_inertia = mass * acc; // N
        // Force along the cylinder, positive compression of the rod (gas pushing down).
        let f_axial = f_gas - f_inertia;
        let f_side = f_axial * beta.tan();
        let f_bearing = (f_axial * f_axial + f_side * f_side).sqrt();

        // Modal participation, millimetres. Fired peaks just after TDC.
        let fire = combustion_envelope(deg);
        let side_n = (f_side.abs() / 4500.0).clamp(0.0, 1.4);
        let pin_n = (f_bearing / 22000.0).clamp(0.0, 1.3);
        let mut eta = vec![0.0; n_modes];
        if n_modes > 0 {
            eta[0] = 0.028 * fire + 0.004 * (pin_n - 0.2);
        }
        if n_modes > 1 {
            eta[1] = 0.046 * fire;
        }
        if n_modes > 2 {
            eta[2] = 0.034 * side_n * (0.35 + 0.65 * fire.max(0.15));
        }
        if n_modes > 3 {
            eta[3] = 0.022 * pin_n;
        }

        h.crank_angle_deg.push(deg);
        h.time_s.push(t);
        h.piston_pin_y_mm.push(pin_y);
        h.conrod_angle_deg.push(beta.to_degrees());
        h.crank_pin_x_mm.push(crank_r * s);
        h.crank_pin_y_mm.push(crank_r * c);
        h.modal_amplitudes_mm.push(eta);
        h.gas_pressure_mpa.push(p);
        h.bearing_force_n.push(f_bearing);
        h.side_force_n.push(f_side);
    }
    h
}

/// Cylinder pressure, MPa. Firing TDC at 0°, 720°, and 1440°.
/// Peak pressure is 3.5 MPa at 12° ATDC.
fn gas_pressure(deg: f64) -> f64 {
    let cycle = deg.rem_euclid(720.0);
    if cycle <= 180.0 {
        if cycle <= 12.0 {
            1.85 + (3.5 - 1.85) * smoothstep(0.0, 12.0, cycle)
        } else {
            0.16 + 3.34 * (-(cycle - 12.0) / 48.0).exp()
        }
    } else if cycle <= 360.0 {
        0.115 + 0.02 * ((cycle - 180.0) / 180.0)
    } else if cycle <= 540.0 {
        0.092
    } else {
        let u = (cycle - 540.0) / 180.0;
        0.10 + 1.75 * u.powf(2.35)
    }
}

fn combustion_envelope(deg: f64) -> f64 {
    let cycle = deg.rem_euclid(720.0);
    if !(0.0..=160.0).contains(&cycle) {
        return 0.04 * gas_pressure(deg);
    }
    if cycle < 12.0 {
        0.45 + 0.55 * (cycle / 12.0)
    } else {
        (-(cycle - 12.0) / 42.0).exp()
    }
}

