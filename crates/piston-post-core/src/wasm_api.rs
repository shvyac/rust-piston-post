//! wasm-bindgen API for the browser post-processor.

use wasm_bindgen::prelude::*;

use crate::session::Session;

#[wasm_bindgen(start)]
pub fn wasm_start() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub struct PostProcessor {
    inner: Session,
}

#[wasm_bindgen]
impl PostProcessor {
    #[wasm_bindgen(constructor)]
    pub fn new() -> PostProcessor {
        PostProcessor {
            inner: Session::demo(),
        }
    }

    pub fn load_demo(&mut self) {
        self.inner = Session::demo();
    }

    pub fn load_json(&mut self, text: &str) -> Result<(), JsValue> {
        self.inner = Session::load_json(text).map_err(|e| JsValue::from_str(&e))?;
        Ok(())
    }

    pub fn load_vtk(&mut self, text: &str) -> Result<(), JsValue> {
        self.inner = Session::load_vtk(text).map_err(|e| JsValue::from_str(&e))?;
        Ok(())
    }

    pub fn load_csv(&mut self, text: &str) -> Result<(), JsValue> {
        self.inner.load_csv(text).map_err(|e| JsValue::from_str(&e))
    }

    pub fn name(&self) -> String {
        self.inner.data.name.clone()
    }

    pub fn node_count(&self) -> usize {
        self.inner.data.mesh.node_count()
    }

    pub fn element_count(&self) -> usize {
        self.inner.data.mesh.element_count()
    }

    pub fn mode_count(&self) -> usize {
        self.inner.data.modes.len()
    }

    pub fn frame_count(&self) -> usize {
        self.inner.frame_count()
    }

    pub fn mode_name(&self, mode: usize) -> String {
        self.inner
            .data
            .modes
            .get(mode)
            .map(|m| m.name.clone())
            .unwrap_or_default()
    }

    pub fn mode_frequency_hz(&self, mode: usize) -> f64 {
        self.inner
            .data
            .modes
            .get(mode)
            .map(|m| m.frequency_hz)
            .unwrap_or(0.0)
    }

    pub fn crank_angle(&self, frame: usize) -> f64 {
        self.inner
            .data
            .history
            .crank_angle_deg
            .get(frame)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn piston_pin_y(&self, frame: usize) -> f64 {
        self.inner
            .data
            .history
            .piston_pin_y_mm
            .get(frame)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn conrod_angle(&self, frame: usize) -> f64 {
        self.inner
            .data
            .history
            .conrod_angle_deg
            .get(frame)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn crank_pin_x(&self, frame: usize) -> f64 {
        self.inner
            .data
            .history
            .crank_pin_x_mm
            .get(frame)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn crank_pin_y(&self, frame: usize) -> f64 {
        self.inner
            .data
            .history
            .crank_pin_y_mm
            .get(frame)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn gas_pressure(&self, frame: usize) -> f64 {
        self.inner
            .data
            .history
            .gas_pressure_mpa
            .get(frame)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn bearing_force(&self, frame: usize) -> f64 {
        self.inner
            .data
            .history
            .bearing_force_n
            .get(frame)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn side_force(&self, frame: usize) -> f64 {
        self.inner
            .data
            .history
            .side_force_n
            .get(frame)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn modal_amplitude(&self, frame: usize, mode: usize) -> f64 {
        self.inner
            .data
            .history
            .modal_amplitudes_mm
            .get(frame)
            .and_then(|r| r.get(mode))
            .copied()
            .unwrap_or(0.0)
    }

    pub fn peak_crown(&self, frame: usize) -> f32 {
        self.inner.crown_um.get(frame).copied().unwrap_or(0.0)
    }

    pub fn peak_skirt(&self, frame: usize) -> f32 {
        self.inner.skirt_um.get(frame).copied().unwrap_or(0.0)
    }

    pub fn bore_mm(&self) -> f64 {
        self.inner.data.engine.bore_mm
    }

    pub fn stroke_mm(&self) -> f64 {
        self.inner.data.engine.stroke_mm
    }

    pub fn conrod_mm(&self) -> f64 {
        self.inner.data.engine.conrod_mm
    }

    pub fn rpm(&self) -> f64 {
        self.inner.data.engine.rpm
    }

    pub fn mag_min(&self) -> f32 {
        self.inner.extrema.mag_min
    }
    pub fn mag_max(&self) -> f32 {
        self.inner.extrema.mag_max
    }
    pub fn axial_min(&self) -> f32 {
        self.inner.extrema.axial_min
    }
    pub fn axial_max(&self) -> f32 {
        self.inner.extrema.axial_max
    }
    pub fn radial_min(&self) -> f32 {
        self.inner.extrema.radial_min
    }
    pub fn radial_max(&self) -> f32 {
        self.inner.extrema.radial_max
    }
    pub fn vm_min(&self) -> f32 {
        self.inner.extrema.vm_min
    }
    pub fn vm_max(&self) -> f32 {
        self.inner.extrema.vm_max
    }
    pub fn peak_disp_um(&self) -> f32 {
        self.inner.extrema.peak_disp_um
    }
    pub fn peak_vm_mpa(&self) -> f32 {
        self.inner.extrema.peak_vm_mpa
    }

    pub fn triangles(&self) -> Vec<u32> {
        self.inner.surface.triangles.clone()
    }

    pub fn edges(&self) -> Vec<u32> {
        self.inner.surface.edges.clone()
    }

    pub fn rest_positions(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.inner.data.mesh.nodes.len() * 3);
        for p in &self.inner.data.mesh.nodes {
            out.push(p[0] as f32);
            out.push(p[1] as f32);
            out.push(p[2] as f32);
        }
        out
    }

    pub fn positions(&mut self, frame: usize, scale: f64) -> Vec<f32> {
        let fields = self.inner.fields(frame, scale);
        flatten3(&fields.positions)
    }

    pub fn field_values(&mut self, frame: usize, field: &str) -> Vec<f32> {
        let fields = self.inner.fields(frame, self.inner_scale());
        match field {
            "axial" => fields.axial_uy_um.clone(),
            "radial" => fields.radial_ur_um.clone(),
            "von_mises" | "stress" => fields.von_mises_mpa.clone(),
            _ => fields.magnitude_um.clone(),
        }
    }

    fn inner_scale(&self) -> f64 {
        1.0
    }

    pub fn eigen_positions(&self, mode: usize, scale: f64, phase: f64) -> Vec<f32> {
        flatten3(&self.inner.eigen_positions(mode, scale, phase))
    }

    pub fn eigen_magnitude(&self, mode: usize, phase: f64) -> Vec<f32> {
        self.inner.eigen_magnitude(mode, phase)
    }

    pub fn export_vtk(&mut self, frame: usize, scale: f64) -> String {
        self.inner.export_vtk_frame(frame, scale)
    }

    pub fn export_csv(&self) -> String {
        self.inner.export_csv_summary()
    }

    pub fn history_series(&self, channel: &str) -> Vec<f32> {
        let h = &self.inner.data.history;
        let n = self.inner.frame_count();
        (0..n)
            .map(|i| match channel {
                "pressure" => h.gas_pressure_mpa.get(i).copied().unwrap_or(0.0) as f32,
                "bearing" => h.bearing_force_n.get(i).copied().unwrap_or(0.0) as f32,
                "side" => h.side_force_n.get(i).copied().unwrap_or(0.0) as f32,
                "crown" => self.inner.crown_um.get(i).copied().unwrap_or(0.0),
                "skirt" => self.inner.skirt_um.get(i).copied().unwrap_or(0.0),
                "crank" => h.crank_angle_deg.get(i).copied().unwrap_or(0.0) as f32,
                other if other.starts_with("eta") => {
                    let mode = other[3..].parse::<usize>().unwrap_or(1).saturating_sub(1);
                    h.modal_amplitudes_mm
                        .get(i)
                        .and_then(|r| r.get(mode))
                        .copied()
                        .unwrap_or(0.0) as f32
                }
                _ => 0.0,
            })
            .collect()
    }
}

fn flatten3(v: &[[f32; 3]]) -> Vec<f32> {
    let mut out = Vec::with_capacity(v.len() * 3);
    for p in v {
        out.push(p[0]);
        out.push(p[1]);
        out.push(p[2]);
    }
    out
}

impl Default for PostProcessor {
    fn default() -> Self {
        Self::new()
    }
}
