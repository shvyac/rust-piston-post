//! Modal superposition and derived nodal fields.

use crate::dataset::Dataset;
use crate::fe::{build_operators, nodal_von_mises, ElementOp, Material};
use crate::mesh::Mesh;

#[derive(Clone, Debug, Default)]
pub struct FrameFields {
    /// Deformed nodal positions in the piston reference frame (mm), elastic part only.
    pub positions: Vec<[f32; 3]>,
    /// Elastic displacement components (mm), unscaled.
    pub displacement: Vec<[f32; 3]>,
    pub magnitude_um: Vec<f32>,
    pub axial_uy_um: Vec<f32>,
    pub radial_ur_um: Vec<f32>,
    pub von_mises_mpa: Vec<f32>,
    pub peak_crown_um: f32,
    pub peak_skirt_um: f32,
}

#[derive(Clone, Debug, Default)]
pub struct CycleExtrema {
    pub mag_min: f32,
    pub mag_max: f32,
    pub axial_min: f32,
    pub axial_max: f32,
    pub radial_min: f32,
    pub radial_max: f32,
    pub vm_min: f32,
    pub vm_max: f32,
    pub peak_disp_um: f32,
    pub peak_vm_mpa: f32,
}

pub struct FieldEngine {
    pub ops: Vec<ElementOp>,
    pub material: Material,
}

impl FieldEngine {
    pub fn new(mesh: &Mesh, material: Material) -> Self {
        Self {
            ops: build_operators(mesh),
            material,
        }
    }

    pub fn evaluate(&self, data: &Dataset, frame: usize, deform_scale: f64) -> FrameFields {
        let n = data.mesh.nodes.len();
        let mut u = vec![[0.0f64; 3]; n];
        if !data.modes.is_empty() && frame < data.history.frames() {
            for (k, mode) in data.modes.iter().enumerate() {
                let eta = data
                    .history
                    .modal_amplitudes_mm
                    .get(frame)
                    .and_then(|row| row.get(k))
                    .copied()
                    .unwrap_or(0.0);
                if eta == 0.0 {
                    continue;
                }
                let m = mode.shape.len().min(n);
                for (ui, phi) in u.iter_mut().zip(mode.shape.iter()).take(m) {
                    ui[0] += phi[0] * eta;
                    ui[1] += phi[1] * eta;
                    ui[2] += phi[2] * eta;
                }
            }
        } else if let Some(static_u) = data.static_displacement.as_ref() {
            let m = static_u.len().min(n);
            u[..m].copy_from_slice(&static_u[..m]);
        }

        let vm = if data.static_von_mises.as_ref().map(|v| v.len() == n).unwrap_or(false)
            && data.modes.is_empty()
        {
            data.static_von_mises.clone().unwrap()
        } else {
            nodal_von_mises(&data.mesh, &self.ops, &u, self.material)
        };

        let mut fields = FrameFields {
            positions: vec![[0.0; 3]; n],
            displacement: vec![[0.0; 3]; n],
            magnitude_um: vec![0.0; n],
            axial_uy_um: vec![0.0; n],
            radial_ur_um: vec![0.0; n],
            von_mises_mpa: vec![0.0; n],
            peak_crown_um: 0.0,
            peak_skirt_um: 0.0,
        };

        for i in 0..n {
            let p = data.mesh.nodes[i];
            let ux = u[i][0];
            let uy = u[i][1];
            let uz = u[i][2];
            let mag = (ux * ux + uy * uy + uz * uz).sqrt();
            let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
            let ur = if r > 1.0e-9 {
                (ux * p[0] + uz * p[2]) / r
            } else {
                0.0
            };
            fields.displacement[i] = [ux as f32, uy as f32, uz as f32];
            fields.magnitude_um[i] = (mag * 1000.0) as f32;
            fields.axial_uy_um[i] = (uy * 1000.0) as f32;
            fields.radial_ur_um[i] = (ur * 1000.0) as f32;
            fields.von_mises_mpa[i] = vm[i] as f32;
            fields.positions[i] = [
                (p[0] + deform_scale * ux) as f32,
                (p[1] + deform_scale * uy) as f32,
                (p[2] + deform_scale * uz) as f32,
            ];
            if data.crown_nodes.get(i).copied().unwrap_or(false) {
                fields.peak_crown_um = fields.peak_crown_um.max(fields.magnitude_um[i]);
            }
            if data.skirt_nodes.get(i).copied().unwrap_or(false) {
                fields.peak_skirt_um = fields.peak_skirt_um.max(fields.magnitude_um[i]);
            }
        }
        fields
    }

    pub fn cycle_extrema(&self, data: &Dataset) -> (CycleExtrema, Vec<f32>, Vec<f32>) {
        let frames = data.history.frames().max(1);
        let mut ext = CycleExtrema {
            mag_min: f32::INFINITY,
            mag_max: f32::NEG_INFINITY,
            axial_min: f32::INFINITY,
            axial_max: f32::NEG_INFINITY,
            radial_min: f32::INFINITY,
            radial_max: f32::NEG_INFINITY,
            vm_min: f32::INFINITY,
            vm_max: f32::NEG_INFINITY,
            peak_disp_um: 0.0,
            peak_vm_mpa: 0.0,
        };
        let mut crown = vec![0.0f32; frames];
        let mut skirt = vec![0.0f32; frames];
        for f in 0..frames {
            let field = self.evaluate(data, f, 1.0);
            crown[f] = field.peak_crown_um;
            skirt[f] = field.peak_skirt_um;
            for i in 0..field.magnitude_um.len() {
                ext.mag_min = ext.mag_min.min(field.magnitude_um[i]);
                ext.mag_max = ext.mag_max.max(field.magnitude_um[i]);
                ext.axial_min = ext.axial_min.min(field.axial_uy_um[i]);
                ext.axial_max = ext.axial_max.max(field.axial_uy_um[i]);
                ext.radial_min = ext.radial_min.min(field.radial_ur_um[i]);
                ext.radial_max = ext.radial_max.max(field.radial_ur_um[i]);
                ext.vm_min = ext.vm_min.min(field.von_mises_mpa[i]);
                ext.vm_max = ext.vm_max.max(field.von_mises_mpa[i]);
            }
        }
        if !ext.mag_min.is_finite() {
            ext = CycleExtrema::default();
        }
        ext.peak_disp_um = ext.mag_max;
        ext.peak_vm_mpa = ext.vm_max;
        // Keep a hair of range so a flat field still colours.
        if (ext.mag_max - ext.mag_min).abs() < 1.0e-6 {
            ext.mag_max = ext.mag_min + 1.0;
        }
        if (ext.vm_max - ext.vm_min).abs() < 1.0e-6 {
            ext.vm_max = ext.vm_min + 1.0;
        }
        (ext, crown, skirt)
    }
}

/// Eigenmode display: x = x0 + scale * Φ_k * sin(phase).
pub fn eigenmode_positions(mesh: &Mesh, shape: &[[f64; 3]], scale: f64, phase: f64) -> Vec<[f32; 3]> {
    let s = scale * phase.sin();
    mesh.nodes
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let d = shape.get(i).copied().unwrap_or([0.0; 3]);
            [
                (p[0] + s * d[0]) as f32,
                (p[1] + s * d[1]) as f32,
                (p[2] + s * d[2]) as f32,
            ]
        })
        .collect()
}

pub fn eigenmode_magnitude_um(shape: &[[f64; 3]], phase: f64) -> Vec<f32> {
    let s = phase.sin().abs();
    shape
        .iter()
        .map(|d| {
            let mag = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            (mag * s * 1000.0) as f32
        })
        .collect()
}
