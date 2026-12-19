//! Stateful post-processing session shared by native tests and the WASM UI.

use crate::dataset::Dataset;
use crate::demo::build_demo;
use crate::fields::{eigenmode_magnitude_um, eigenmode_positions, CycleExtrema, FieldEngine, FrameFields};
use crate::io_csv::{apply_csv_history, export_csv, import_csv};
use crate::io_json::import_json;
use crate::io_vtk::{dataset_from_vtk, export_vtk};
use crate::surface::{extract_surface, SurfaceTopo};

pub struct Session {
    pub data: Dataset,
    pub engine: FieldEngine,
    pub extrema: CycleExtrema,
    pub crown_um: Vec<f32>,
    pub skirt_um: Vec<f32>,
    pub surface: SurfaceTopo,
    last_frame: usize,
    last_scale: f64,
    last_fields: FrameFields,
}

impl Session {
    pub fn demo() -> Self {
        Self::from_dataset(build_demo())
    }

    pub fn from_dataset(mut data: Dataset) -> Self {
        data.classify_regions();
        let engine = FieldEngine::new(&data.mesh, data.material);
        let (extrema, crown_um, skirt_um) = engine.cycle_extrema(&data);
        let surface = extract_surface(&data.mesh);
        let last_fields = engine.evaluate(&data, 0, 1.0);
        Self {
            data,
            engine,
            extrema,
            crown_um,
            skirt_um,
            surface,
            last_frame: 0,
            last_scale: 1.0,
            last_fields,
        }
    }

    pub fn load_json(text: &str) -> Result<Self, String> {
        Ok(Self::from_dataset(import_json(text)?))
    }

    pub fn load_vtk(text: &str) -> Result<Self, String> {
        Ok(Self::from_dataset(dataset_from_vtk(text)?))
    }

    pub fn load_csv(&mut self, text: &str) -> Result<(), String> {
        let history = import_csv(text)?;
        apply_csv_history(&mut self.data, history);
        self.recompute();
        Ok(())
    }

    fn recompute(&mut self) {
        self.engine = FieldEngine::new(&self.data.mesh, self.data.material);
        let (extrema, crown_um, skirt_um) = self.engine.cycle_extrema(&self.data);
        self.extrema = extrema;
        self.crown_um = crown_um;
        self.skirt_um = skirt_um;
        self.surface = extract_surface(&self.data.mesh);
        self.last_fields = self.engine.evaluate(&self.data, 0, self.last_scale);
        self.last_frame = 0;
    }

    pub fn frame_count(&self) -> usize {
        self.data.frame_count()
    }

    pub fn fields(&mut self, frame: usize, scale: f64) -> &FrameFields {
        let frame = frame.min(self.frame_count().saturating_sub(1));
        if frame != self.last_frame || (scale - self.last_scale).abs() > 1.0e-12 {
            self.last_fields = self.engine.evaluate(&self.data, frame, scale);
            self.last_frame = frame;
            self.last_scale = scale;
        }
        &self.last_fields
    }

    pub fn export_vtk_frame(&mut self, frame: usize, scale: f64) -> String {
        let fields = self.fields(frame, scale).clone();
        let ca = self
            .data
            .history
            .crank_angle_deg
            .get(frame)
            .copied()
            .unwrap_or(0.0);
        export_vtk(
            &self.data,
            &fields,
            &format!("piston-post frame {frame} crank {ca:.1} deg"),
        )
    }

    pub fn export_csv_summary(&self) -> String {
        export_csv(&self.data, &self.crown_um, &self.skirt_um)
    }

    pub fn eigen_positions(&self, mode: usize, scale: f64, phase: f64) -> Vec<[f32; 3]> {
        let shape = self
            .data
            .modes
            .get(mode)
            .map(|m| m.shape.as_slice())
            .unwrap_or(&[]);
        eigenmode_positions(&self.data.mesh, shape, scale, phase)
    }

    pub fn eigen_magnitude(&self, mode: usize, phase: f64) -> Vec<f32> {
        let shape = self
            .data
            .modes
            .get(mode)
            .map(|m| m.shape.as_slice())
            .unwrap_or(&[]);
        eigenmode_magnitude_um(shape, phase)
    }
}
