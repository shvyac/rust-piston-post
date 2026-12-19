use piston_post_core::demo::build_demo;
use piston_post_core::fe::{uniaxial_bar_von_mises, Material, ALSI_E_MPA};
use piston_post_core::fields::FieldEngine;
use piston_post_core::io_csv::import_csv;
use piston_post_core::io_json::{export_json, import_json};
use piston_post_core::io_vtk::import_vtk;
use piston_post_core::mesh::Mesh;
use piston_post_core::session::Session;
use piston_post_core::surface::extract_surface;

#[test]
fn modal_superposition_matches_closed_form() {
    let mut data = build_demo();
    // Replace modes with a single unit axial translation so the sum is exact.
    let n = data.mesh.nodes.len();
    data.modes.truncate(1);
    data.modes[0].shape = vec![[0.0, 1.0, 0.0]; n];
    for row in &mut data.history.modal_amplitudes_mm {
        row.clear();
        row.push(0.025); // 25 µm
    }
    let engine = FieldEngine::new(&data.mesh, data.material);
    let scale = 100.0;
    let fields = engine.evaluate(&data, 10, scale);
    let p0 = data.mesh.nodes[0];
    let got = fields.positions[0];
    let expect_y = (p0[1] + scale * 0.025) as f32;
    assert!((got[1] - expect_y).abs() < 1.0e-4, "y {} vs {}", got[1], expect_y);
    assert!((fields.magnitude_um[0] - 25.0).abs() < 1.0e-3);
    assert!((fields.axial_uy_um[0] - 25.0).abs() < 1.0e-3);
}

#[test]
fn von_mises_uniaxial_bar() {
    let strain = 1.0e-3;
    let mat = Material::default();
    let vm = uniaxial_bar_von_mises(strain, mat);
    let expect = ALSI_E_MPA * strain; // 70 MPa
    assert!(
        (vm - expect).abs() / expect < 1.0e-6,
        "von Mises {vm} MPa, expected {expect}"
    );
}

#[test]
fn json_roundtrip_preserves_mesh_and_history() {
    let demo = build_demo();
    let text = export_json(&demo).expect("export json");
    let loaded = import_json(&text).expect("import json");
    assert_eq!(loaded.mesh.nodes.len(), demo.mesh.nodes.len());
    assert_eq!(loaded.mesh.elements.len(), demo.mesh.elements.len());
    assert_eq!(loaded.modes.len(), 4);
    assert_eq!(loaded.history.frames(), demo.history.frames());
    let p_peak = loaded
        .history
        .gas_pressure_mpa
        .iter()
        .cloned()
        .fold(0.0, f64::max);
    assert!((p_peak - 3.5).abs() < 1.0e-6, "peak pressure {p_peak}");
}

#[test]
fn vtk_export_and_reimport() {
    let mut session = Session::demo();
    let vtk = session.export_vtk_frame(12, 1.0);
    assert!(vtk.contains("DATASET UNSTRUCTURED_GRID"));
    assert!(vtk.contains("SCALARS displacement_um"));
    assert!(vtk.contains("SCALARS von_mises_mpa"));
    assert!(vtk.contains("VECTORS displacement_mm"));
    let imported = import_vtk(&vtk).expect("parse exported vtk");
    assert_eq!(imported.mesh.nodes.len(), session.data.mesh.nodes.len());
    assert_eq!(imported.mesh.elements.len(), session.data.mesh.elements.len());
    assert!(imported.displacement.is_some());
    assert!(imported.von_mises.is_some());
}

#[test]
fn csv_time_history_parses() {
    let session = Session::demo();
    let csv = session.export_csv_summary();
    assert!(csv.starts_with("crank_angle_deg"));
    let hist = import_csv(&csv).expect("csv");
    assert_eq!(hist.frames(), session.frame_count());
    assert!(hist.gas_pressure_mpa.iter().cloned().fold(0.0, f64::max) > 3.0);
}

#[test]
fn demo_mesh_is_all_hex_with_positive_volume() {
    let demo = build_demo();
    assert!(demo.mesh.elements.len() > 500, "elements {}", demo.mesh.elements.len());
    assert_eq!(demo.modes.len(), 4);
    assert_eq!(demo.history.frames(), 1441);
    for el in &demo.mesh.elements {
        assert_eq!(el.nodes.len(), 8);
        for &id in &el.nodes {
            assert!(id < demo.mesh.nodes.len());
        }
    }
    let vmin = demo.mesh.min_hex8_volume();
    assert!(vmin > 0.0, "non-positive hex volume {vmin}");
    let surf = extract_surface(&demo.mesh);
    assert!(surf.triangles.len() > 100);
}

#[test]
fn cycle_extrema_cover_fired_peak() {
    let session = Session::demo();
    assert!(session.extrema.peak_disp_um > 5.0, "peak disp {}", session.extrema.peak_disp_um);
    assert!(session.extrema.peak_vm_mpa > 1.0, "peak vm {}", session.extrema.peak_vm_mpa);
    let peak_p = session
        .data
        .history
        .gas_pressure_mpa
        .iter()
        .cloned()
        .fold(0.0, f64::max);
    assert!((peak_p - 3.5).abs() < 1.0e-9);
    // Peak pressure at 12° ATDC of the first firing.
    let i = session
        .data
        .history
        .gas_pressure_mpa
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .unwrap()
        .0;
    let ca = session.data.history.crank_angle_deg[i] % 720.0;
    assert!((ca - 12.0).abs() < 1.0e-6, "peak at {ca} deg");
}

#[test]
fn mesh_bounds_are_finite() {
    let mesh = Mesh::default();
    let (mn, mx) = mesh.bounds();
    assert_eq!(mn, [0.0; 3]);
    assert_eq!(mx, [0.0; 3]);
}
