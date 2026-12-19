//! 3D linear-elastic strain-displacement recovery and Von Mises stress.

use crate::mesh::{det3, hex8_shape_deriv, inv3, jacobian, Element, ElementType, Mesh};

/// Aluminium-silicon piston alloy.
pub const ALSI_E_MPA: f64 = 70_000.0;
pub const ALSI_NU: f64 = 0.33;

#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub e_mpa: f64,
    pub nu: f64,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            e_mpa: ALSI_E_MPA,
            nu: ALSI_NU,
        }
    }
}

impl Material {
    /// Isotropic 6x6 constitutive matrix, Voigt order [xx, yy, zz, xy, yz, zx],
    /// engineering shear strains.
    pub fn d_matrix(&self) -> [[f64; 6]; 6] {
        let e = self.e_mpa;
        let nu = self.nu;
        let lambda = e * nu / ((1.0 + nu) * (1.0 - 2.0 * nu));
        let mu = e / (2.0 * (1.0 + nu));
        let mut d = [[0.0; 6]; 6];
        d[0][0] = lambda + 2.0 * mu;
        d[1][1] = lambda + 2.0 * mu;
        d[2][2] = lambda + 2.0 * mu;
        d[0][1] = lambda;
        d[0][2] = lambda;
        d[1][0] = lambda;
        d[1][2] = lambda;
        d[2][0] = lambda;
        d[2][1] = lambda;
        d[3][3] = mu;
        d[4][4] = mu;
        d[5][5] = mu;
        d
    }
}

pub fn von_mises(s: [f64; 6]) -> f64 {
    let (sx, sy, sz, txy, tyz, tzx) = (s[0], s[1], s[2], s[3], s[4], s[5]);
    let a = (sx - sy).powi(2) + (sy - sz).powi(2) + (sz - sx).powi(2);
    let b = 6.0 * (txy * txy + tyz * tyz + tzx * tzx);
    (0.5 * (a + b)).max(0.0).sqrt()
}

/// Precomputed centroid strain-displacement operator for one element.
#[derive(Clone, Debug)]
pub struct ElementOp {
    pub nodes: Vec<usize>,
    /// B matrix, 6 rows by 3*n_nodes columns, row-major.
    pub b: Vec<f64>,
    pub n_nodes: usize,
}

impl ElementOp {
    pub fn strain(&self, disp: &[[f64; 3]]) -> [f64; 6] {
        let nd = self.n_nodes;
        let mut u = [0.0; 60];
        for (i, &nid) in self.nodes.iter().enumerate() {
            u[3 * i] = disp[nid][0];
            u[3 * i + 1] = disp[nid][1];
            u[3 * i + 2] = disp[nid][2];
        }
        let mut eps = [0.0; 6];
        for (r, slot) in eps.iter_mut().enumerate() {
            let mut acc = 0.0;
            let row = r * nd * 3;
            for (c, uc) in u.iter().enumerate().take(nd * 3) {
                acc += self.b[row + c] * uc;
            }
            *slot = acc;
        }
        eps
    }
}

pub fn build_operators(mesh: &Mesh) -> Vec<ElementOp> {
    mesh.elements.iter().filter_map(|el| element_op(mesh, el)).collect()
}

fn element_op(mesh: &Mesh, el: &Element) -> Option<ElementOp> {
    let nn = el.etype.node_count();
    if el.nodes.len() != nn {
        return None;
    }
    let mut coords = vec![[0.0; 3]; nn];
    for (i, coord) in coords.iter_mut().enumerate() {
        let id = el.nodes[i];
        if id >= mesh.nodes.len() {
            return None;
        }
        *coord = mesh.nodes[id];
    }
    let (dn_nat, _n) = shape_deriv_centroid(el.etype)?;
    // Physical derivatives via J^{-1}.
    let j = jacobian(&coords, &dn_nat);
    if det3(j).abs() < 1.0e-16 {
        return None;
    }
    let inv = inv3(j)?;
    let mut dn = vec![[0.0; 3]; nn];
    for i in 0..nn {
        for (a, dna) in dn[i].iter_mut().enumerate() {
            *dna = inv[a][0] * dn_nat[i][0] + inv[a][1] * dn_nat[i][1] + inv[a][2] * dn_nat[i][2];
        }
    }
    let mut b = vec![0.0; 6 * nn * 3];
    let cols = nn * 3;
    for i in 0..nn {
        let dx = dn[i][0];
        let dy = dn[i][1];
        let dz = dn[i][2];
        // εxx
        b[3 * i] = dx;
        // εyy
        b[cols + 3 * i + 1] = dy;
        // εzz
        b[2 * cols + 3 * i + 2] = dz;
        // γxy
        b[3 * cols + 3 * i] = dy;
        b[3 * cols + 3 * i + 1] = dx;
        // γyz
        b[4 * cols + 3 * i + 1] = dz;
        b[4 * cols + 3 * i + 2] = dy;
        // γzx
        b[5 * cols + 3 * i] = dz;
        b[5 * cols + 3 * i + 2] = dx;
    }
    Some(ElementOp {
        nodes: el.nodes.clone(),
        b,
        n_nodes: nn,
    })
}

fn shape_deriv_centroid(etype: ElementType) -> Option<(Vec<[f64; 3]>, Vec<f64>)> {
    match etype {
        ElementType::Hex8 => {
            let (n, dn) = hex8_shape_deriv([0.0, 0.0, 0.0]);
            Some((dn.to_vec(), n.to_vec()))
        }
        ElementType::Hex20 => Some(hex20_centroid()),
        ElementType::Tet4 => Some(tet4_deriv()),
        ElementType::Tet10 => Some(tet10_centroid()),
    }
}

fn hex20_centroid() -> (Vec<[f64; 3]>, Vec<f64>) {
    // Serendipity HEX20 at (0,0,0). Corner nodes 0..7, mid-edges 8..19.
    const CORNER: [[f64; 3]; 8] = [
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];
    // Mid-edge natural coordinates.
    const MID: [[f64; 3]; 12] = [
        [0.0, -1.0, -1.0],
        [1.0, 0.0, -1.0],
        [0.0, 1.0, -1.0],
        [-1.0, 0.0, -1.0],
        [0.0, -1.0, 1.0],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [-1.0, 0.0, 1.0],
        [-1.0, -1.0, 0.0],
        [1.0, -1.0, 0.0],
        [1.0, 1.0, 0.0],
        [-1.0, 1.0, 0.0],
    ];
    let xi = [0.0, 0.0, 0.0];
    let mut n = vec![0.0; 20];
    let mut dn = vec![[0.0; 3]; 20];

    // Evaluate by finite product rules at centroid using analytic derivatives.
    for i in 0..8 {
        let sx = CORNER[i][0];
        let sy = CORNER[i][1];
        let sz = CORNER[i][2];
        // N = 1/8 (1+ξξi)(1+ηηi)(1+ζζi)(ξξi+ηηi+ζζi-2)
        let a = 1.0 + sx * xi[0];
        let b = 1.0 + sy * xi[1];
        let c = 1.0 + sz * xi[2];
        let s = sx * xi[0] + sy * xi[1] + sz * xi[2] - 2.0;
        n[i] = 0.125 * a * b * c * s;
        dn[i][0] = 0.125 * (sx * b * c * s + a * b * c * sx);
        dn[i][1] = 0.125 * (sy * a * c * s + a * b * c * sy);
        dn[i][2] = 0.125 * (sz * a * b * s + a * b * c * sz);
    }
    for (k, mid) in MID.iter().enumerate() {
        let i = 8 + k;
        let mx = mid[0];
        let my = mid[1];
        let mz = mid[2];
        if mx.abs() < 0.5 {
            // edge along ξ: N = 1/4 (1-ξ^2)(1+η ηi)(1+ζ ζi)
            let b = 1.0 + my * xi[1];
            let c = 1.0 + mz * xi[2];
            n[i] = 0.25 * (1.0 - xi[0] * xi[0]) * b * c;
            dn[i][0] = 0.25 * (-2.0 * xi[0]) * b * c;
            dn[i][1] = 0.25 * (1.0 - xi[0] * xi[0]) * my * c;
            dn[i][2] = 0.25 * (1.0 - xi[0] * xi[0]) * b * mz;
        } else if my.abs() < 0.5 {
            let a = 1.0 + mx * xi[0];
            let c = 1.0 + mz * xi[2];
            n[i] = 0.25 * a * (1.0 - xi[1] * xi[1]) * c;
            dn[i][0] = 0.25 * mx * (1.0 - xi[1] * xi[1]) * c;
            dn[i][1] = 0.25 * a * (-2.0 * xi[1]) * c;
            dn[i][2] = 0.25 * a * (1.0 - xi[1] * xi[1]) * mz;
        } else {
            let a = 1.0 + mx * xi[0];
            let b = 1.0 + my * xi[1];
            n[i] = 0.25 * a * b * (1.0 - xi[2] * xi[2]);
            dn[i][0] = 0.25 * mx * b * (1.0 - xi[2] * xi[2]);
            dn[i][1] = 0.25 * a * my * (1.0 - xi[2] * xi[2]);
            dn[i][2] = 0.25 * a * b * (-2.0 * xi[2]);
        }
    }
    (dn, n)
}

fn tet4_deriv() -> (Vec<[f64; 3]>, Vec<f64>) {
    // Natural tet: N1=1-r-s-t, N2=r, N3=s, N4=t. Centroid derivatives equal corner derivatives
    // because TET4 is linear. Use reference derivatives; Jacobian maps to physical space.
    let dn = vec![
        [-1.0, -1.0, -1.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let n = vec![0.25, 0.25, 0.25, 0.25];
    (dn, n)
}

fn tet10_centroid() -> (Vec<[f64; 3]>, Vec<f64>) {
    // Quadratic tet, nodes: 4 corners then mid-edges
    // 4:01 5:12 6:20 7:03 8:13 9:23
    // Evaluate shape derivatives at centroid L1=L2=L3=L4=0.25 by finite differences
    // on the natural shape functions for robustness.
    let h = 1.0e-6;
    let c = [0.25, 0.25, 0.25];
    let n0 = tet10_n(c);
    let mut dn = vec![[0.0; 3]; 10];
    for a in 0..3 {
        let mut cp = c;
        let mut cm = c;
        cp[a] += h;
        cm[a] -= h;
        let np = tet10_n(cp);
        let nm = tet10_n(cm);
        for i in 0..10 {
            dn[i][a] = (np[i] - nm[i]) / (2.0 * h);
        }
    }
    (dn, n0.to_vec())
}

fn tet10_n(rst: [f64; 3]) -> [f64; 10] {
    let r = rst[0];
    let s = rst[1];
    let t = rst[2];
    let l1 = 1.0 - r - s - t;
    let l2 = r;
    let l3 = s;
    let l4 = t;
    [
        l1 * (2.0 * l1 - 1.0),
        l2 * (2.0 * l2 - 1.0),
        l3 * (2.0 * l3 - 1.0),
        l4 * (2.0 * l4 - 1.0),
        4.0 * l1 * l2,
        4.0 * l2 * l3,
        4.0 * l3 * l1,
        4.0 * l1 * l4,
        4.0 * l2 * l4,
        4.0 * l3 * l4,
    ]
}

/// Recover nodal Von Mises stress (MPa) from a displacement field (mm).
pub fn nodal_von_mises(mesh: &Mesh, ops: &[ElementOp], disp: &[[f64; 3]], mat: Material) -> Vec<f64> {
    let d = mat.d_matrix();
    let mut acc = vec![0.0; mesh.nodes.len()];
    let mut w = vec![0.0; mesh.nodes.len()];
    for op in ops {
        let eps = op.strain(disp);
        let mut sig = [0.0; 6];
        for (r, sr) in sig.iter_mut().enumerate() {
            for (c, ec) in eps.iter().enumerate() {
                *sr += d[r][c] * ec;
            }
        }
        let vm = von_mises(sig);
        for &nid in &op.nodes {
            acc[nid] += vm;
            w[nid] += 1.0;
        }
    }
    for i in 0..acc.len() {
        if w[i] > 0.0 {
            acc[i] /= w[i];
        }
    }
    acc
}

/// Uniaxial-stress bar: axial strain `strain` along Y with Poisson contraction.
/// Recovered Von Mises stress equals `E * strain`.
pub fn uniaxial_bar_von_mises(strain: f64, mat: Material) -> f64 {
    let mesh = unit_bar_mesh();
    let ops = build_operators(&mesh);
    let mut disp = vec![[0.0; 3]; mesh.nodes.len()];
    for (i, p) in mesh.nodes.iter().enumerate() {
        disp[i][0] = -mat.nu * strain * p[0];
        disp[i][1] = strain * p[1];
        disp[i][2] = -mat.nu * strain * p[2];
    }
    let vm = nodal_von_mises(&mesh, &ops, &disp, mat);
    vm.iter().sum::<f64>() / vm.len() as f64
}

pub fn unit_bar_mesh() -> Mesh {
    // 10 mm cube, VTK HEX8 order, Y vertical.
    let nodes = vec![
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [10.0, 10.0, 0.0],
        [0.0, 10.0, 0.0],
        [0.0, 0.0, 10.0],
        [10.0, 0.0, 10.0],
        [10.0, 10.0, 10.0],
        [0.0, 10.0, 10.0],
    ];
    Mesh {
        nodes,
        elements: vec![Element {
            etype: ElementType::Hex8,
            nodes: vec![0, 1, 2, 3, 4, 5, 6, 7],
        }],
    }
}
