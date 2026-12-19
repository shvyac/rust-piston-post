//! Unstructured 3D mesh: HEX8, HEX20, TET4, TET10.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementType {
    Hex8,
    Hex20,
    Tet4,
    Tet10,
}

impl ElementType {
    pub fn node_count(self) -> usize {
        match self {
            ElementType::Hex8 => 8,
            ElementType::Hex20 => 20,
            ElementType::Tet4 => 4,
            ElementType::Tet10 => 10,
        }
    }

    pub fn vtk_type(self) -> i32 {
        match self {
            ElementType::Tet4 => 10,
            ElementType::Hex8 => 12,
            ElementType::Tet10 => 24,
            ElementType::Hex20 => 25,
        }
    }

    pub fn from_vtk(code: i32) -> Option<Self> {
        match code {
            10 => Some(ElementType::Tet4),
            12 => Some(ElementType::Hex8),
            24 => Some(ElementType::Tet10),
            25 => Some(ElementType::Hex20),
            _ => None,
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "hex8" | "hexa8" | "c3d8" | "hex" => Some(ElementType::Hex8),
            "hex20" | "hexa20" | "c3d20" => Some(ElementType::Hex20),
            "tet4" | "tetra4" | "c3d4" | "tet" => Some(ElementType::Tet4),
            "tet10" | "tetra10" | "c3d10" => Some(ElementType::Tet10),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ElementType::Hex8 => "hex8",
            ElementType::Hex20 => "hex20",
            ElementType::Tet4 => "tet4",
            ElementType::Tet10 => "tet10",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Element {
    pub etype: ElementType,
    pub nodes: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    /// Nodal coordinates in millimetres.
    pub nodes: Vec<[f64; 3]>,
    pub elements: Vec<Element>,
}

impl Mesh {
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn element_count(&self) -> usize {
        self.elements.len()
    }

    pub fn bounds(&self) -> ([f64; 3], [f64; 3]) {
        let mut mn = [f64::INFINITY; 3];
        let mut mx = [f64::NEG_INFINITY; 3];
        for p in &self.nodes {
            for k in 0..3 {
                mn[k] = mn[k].min(p[k]);
                mx[k] = mx[k].max(p[k]);
            }
        }
        if self.nodes.is_empty() {
            return ([0.0; 3], [0.0; 3]);
        }
        (mn, mx)
    }

    /// Signed volume of a HEX8 (positive for right-handed VTK ordering).
    pub fn hex8_volume(nodes: &[[f64; 3]; 8]) -> f64 {
        // Decompose into 6 tetrahedra is expensive; use 2x2x2 Gauss detJ.
        const G: f64 = 0.577_350_269_189_625_7;
        let gps = [
            [-G, -G, -G],
            [G, -G, -G],
            [G, G, -G],
            [-G, G, -G],
            [-G, -G, G],
            [G, -G, G],
            [G, G, G],
            [-G, G, G],
        ];
        let mut vol = 0.0;
        for gp in gps {
            let (_n, dndx) = hex8_shape_deriv(gp);
            let j = jacobian(nodes, &dndx);
            vol += det3(j);
        }
        vol
    }

    pub fn min_hex8_volume(&self) -> f64 {
        let mut vmin = f64::INFINITY;
        for el in &self.elements {
            if el.etype != ElementType::Hex8 || el.nodes.len() != 8 {
                continue;
            }
            let mut c = [[0.0; 3]; 8];
            for (slot, &nid) in c.iter_mut().zip(el.nodes.iter()) {
                *slot = self.nodes[nid];
            }
            vmin = vmin.min(Self::hex8_volume(&c));
        }
        vmin
    }
}

pub fn hex8_shape_deriv(xi: [f64; 3]) -> ([f64; 8], [[f64; 3]; 8]) {
    // VTK / standard corner order.
    const C: [[f64; 3]; 8] = [
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];
    let mut n = [0.0; 8];
    let mut dn = [[0.0; 3]; 8];
    for i in 0..8 {
        let sx = C[i][0];
        let sy = C[i][1];
        let sz = C[i][2];
        let a = 1.0 + sx * xi[0];
        let b = 1.0 + sy * xi[1];
        let c = 1.0 + sz * xi[2];
        n[i] = 0.125 * a * b * c;
        dn[i][0] = 0.125 * sx * b * c;
        dn[i][1] = 0.125 * sy * a * c;
        dn[i][2] = 0.125 * sz * a * b;
    }
    (n, dn)
}

pub fn jacobian(coords: &[[f64; 3]], dndx: &[[f64; 3]]) -> [[f64; 3]; 3] {
    let mut j = [[0.0; 3]; 3];
    for (p, dn) in coords.iter().zip(dndx.iter()) {
        for a in 0..3 {
            for (b, pb) in p.iter().enumerate() {
                j[a][b] += dn[a] * pb;
            }
        }
    }
    j
}

pub fn det3(m: [[f64; 3]; 3]) -> f64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

pub fn inv3(m: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let d = det3(m);
    if d.abs() < 1.0e-18 {
        return None;
    }
    let inv_d = 1.0 / d;
    let mut inv = [[0.0; 3]; 3];
    inv[0][0] = (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * inv_d;
    inv[0][1] = (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv_d;
    inv[0][2] = (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv_d;
    inv[1][0] = (m[1][2] * m[2][0] - m[1][0] * m[2][2]) * inv_d;
    inv[1][1] = (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv_d;
    inv[1][2] = (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv_d;
    inv[2][0] = (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * inv_d;
    inv[2][1] = (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv_d;
    inv[2][2] = (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv_d;
    Some(inv)
}

/// HEX8 faces, each 4 corner nodes in outward order when the hex is right-handed.
pub const HEX8_FACES: [[usize; 4]; 6] = [
    [0, 3, 2, 1],
    [4, 5, 6, 7],
    [0, 1, 5, 4],
    [1, 2, 6, 5],
    [2, 3, 7, 6],
    [3, 0, 4, 7],
];

pub const HEX8_EDGES: [[usize; 2]; 12] = [
    [0, 1],
    [1, 2],
    [2, 3],
    [3, 0],
    [4, 5],
    [5, 6],
    [6, 7],
    [7, 4],
    [0, 4],
    [1, 5],
    [2, 6],
    [3, 7],
];

pub const TET4_FACES: [[usize; 3]; 4] = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [0, 3, 2]];

pub const TET4_EDGES: [[usize; 2]; 6] = [[0, 1], [1, 2], [2, 0], [0, 3], [1, 3], [2, 3]];
