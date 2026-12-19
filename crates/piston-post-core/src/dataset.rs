//! Unified post-processing dataset.

use crate::fe::Material;
use crate::mesh::Mesh;

#[derive(Clone, Debug)]
pub struct ModeShape {
    pub name: String,
    pub frequency_hz: f64,
    /// Mode shape, millimetres per unit modal amplitude (max |Φ| ≈ 1 mm).
    pub shape: Vec<[f64; 3]>,
}

#[derive(Clone, Debug, Default)]
pub struct History {
    pub crank_angle_deg: Vec<f64>,
    pub time_s: Vec<f64>,
    pub piston_pin_y_mm: Vec<f64>,
    pub conrod_angle_deg: Vec<f64>,
    pub crank_pin_x_mm: Vec<f64>,
    pub crank_pin_y_mm: Vec<f64>,
    /// `[frame][mode]` modal amplitudes in millimetres.
    pub modal_amplitudes_mm: Vec<Vec<f64>>,
    pub gas_pressure_mpa: Vec<f64>,
    pub bearing_force_n: Vec<f64>,
    pub side_force_n: Vec<f64>,
}

impl History {
    pub fn frames(&self) -> usize {
        self.crank_angle_deg.len()
    }
}

#[derive(Clone, Debug)]
pub struct EngineSpec {
    pub bore_mm: f64,
    pub stroke_mm: f64,
    pub conrod_mm: f64,
    pub rpm: f64,
    pub peak_pressure_mpa: f64,
    pub peak_pressure_atdc_deg: f64,
    pub revolutions: f64,
}

impl Default for EngineSpec {
    fn default() -> Self {
        Self {
            bore_mm: 86.0,
            stroke_mm: 86.0,
            conrod_mm: 145.0,
            rpm: 3000.0,
            peak_pressure_mpa: 3.5,
            peak_pressure_atdc_deg: 12.0,
            revolutions: 4.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Dataset {
    pub name: String,
    pub mesh: Mesh,
    pub modes: Vec<ModeShape>,
    pub history: History,
    pub material: Material,
    pub engine: EngineSpec,
    pub crown_nodes: Vec<bool>,
    pub skirt_nodes: Vec<bool>,
    pub static_displacement: Option<Vec<[f64; 3]>>,
    pub static_von_mises: Option<Vec<f64>>,
}

impl Dataset {
    pub fn frame_count(&self) -> usize {
        self.history.frames().max(1)
    }

    pub fn classify_regions(&mut self) {
        let n = self.mesh.nodes.len();
        if self.crown_nodes.len() == n && self.skirt_nodes.len() == n {
            return;
        }
        let (mn, mx) = self.mesh.bounds();
        let y0 = mn[1];
        let y1 = mx[1];
        let span = (y1 - y0).max(1.0e-6);
        let mut rmax: f64 = 0.0;
        for p in &self.mesh.nodes {
            rmax = rmax.max((p[0] * p[0] + p[2] * p[2]).sqrt());
        }
        self.crown_nodes = vec![false; n];
        self.skirt_nodes = vec![false; n];
        for (i, p) in self.mesh.nodes.iter().enumerate() {
            let yn = (p[1] - y0) / span;
            let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
            self.crown_nodes[i] = yn > 0.82;
            self.skirt_nodes[i] = yn < 0.38 && r > 0.72 * rmax;
        }
    }
}
