//! VTK Legacy unstructured-grid import and export.

use crate::dataset::Dataset;
use crate::fields::FrameFields;
use crate::mesh::{Element, ElementType, Mesh};

pub fn export_vtk(data: &Dataset, fields: &FrameFields, title: &str) -> String {
    let n = data.mesh.nodes.len();
    let mut out = String::new();
    out.push_str("# vtk DataFile Version 3.0\n");
    out.push_str(title);
    out.push('\n');
    out.push_str("ASCII\n");
    out.push_str("DATASET UNSTRUCTURED_GRID\n");
    out.push_str(&format!("POINTS {n} float\n"));
    for p in &fields.positions {
        out.push_str(&format!("{} {} {}\n", p[0], p[1], p[2]));
    }
    let mut conn_size = 0usize;
    for el in &data.mesh.elements {
        conn_size += 1 + el.nodes.len();
    }
    out.push_str(&format!(
        "CELLS {} {}\n",
        data.mesh.elements.len(),
        conn_size
    ));
    for el in &data.mesh.elements {
        out.push_str(&format!("{}", el.nodes.len()));
        for id in &el.nodes {
            out.push_str(&format!(" {id}"));
        }
        out.push('\n');
    }
    out.push_str(&format!("CELL_TYPES {}\n", data.mesh.elements.len()));
    for el in &data.mesh.elements {
        out.push_str(&format!("{}\n", el.etype.vtk_type()));
    }
    out.push_str(&format!("POINT_DATA {n}\n"));
    write_scalar(&mut out, "displacement_um", &fields.magnitude_um);
    write_scalar(&mut out, "axial_uy_um", &fields.axial_uy_um);
    write_scalar(&mut out, "radial_ur_um", &fields.radial_ur_um);
    write_scalar(&mut out, "von_mises_mpa", &fields.von_mises_mpa);
    out.push_str("VECTORS displacement_mm float\n");
    for d in &fields.displacement {
        out.push_str(&format!("{} {} {}\n", d[0], d[1], d[2]));
    }
    out
}

fn write_scalar(out: &mut String, name: &str, values: &[f32]) {
    out.push_str(&format!("SCALARS {name} float 1\n"));
    out.push_str("LOOKUP_TABLE default\n");
    for v in values {
        out.push_str(&format!("{v}\n"));
    }
}

pub fn import_vtk(text: &str) -> Result<MeshImport, String> {
    let mut lines = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty());
    let header = lines.next().ok_or("empty VTK file")?;
    if !header.to_ascii_lowercase().contains("vtk") {
        return Err("not a VTK Legacy file".into());
    }
    let _title = lines.next().unwrap_or("");
    let format = lines.next().unwrap_or("").to_ascii_uppercase();
    if format.contains("BINARY") {
        return Err("binary VTK Legacy is not supported; export ASCII".into());
    }
    let dataset = lines.next().unwrap_or("").to_ascii_uppercase();
    if !dataset.contains("UNSTRUCTURED_GRID") && !dataset.contains("POLYDATA") {
        return Err(format!("unsupported VTK dataset: {dataset}"));
    }

    let tokens: Vec<&str> = text.split_whitespace().collect();
    let mut i = 0usize;
    let mut points: Vec<[f64; 3]> = Vec::new();
    let mut elements: Vec<Element> = Vec::new();
    let mut scalars: Vec<(String, Vec<f64>)> = Vec::new();
    let mut vectors: Vec<(String, Vec<[f64; 3]>)> = Vec::new();

    while i < tokens.len() {
        let key = tokens[i].to_ascii_uppercase();
        if key == "POINTS" {
            let n: usize = tokens.get(i + 1).ok_or("POINTS count")?.parse().map_err(|_| "POINTS count")?;
            i += 3; // POINTS n type
            points.reserve(n);
            for _ in 0..n {
                let x = parse_f(tokens.get(i))?;
                let y = parse_f(tokens.get(i + 1))?;
                let z = parse_f(tokens.get(i + 2))?;
                points.push([x, y, z]);
                i += 3;
            }
            continue;
        }
        if key == "CELLS" {
            let n: usize = tokens.get(i + 1).ok_or("CELLS count")?.parse().map_err(|_| "CELLS count")?;
            i += 3;
            let mut raw = Vec::with_capacity(n);
            for _ in 0..n {
                let m: usize = tokens.get(i).ok_or("cell size")?.parse().map_err(|_| "cell size")?;
                i += 1;
                let mut ids = Vec::with_capacity(m);
                for _ in 0..m {
                    let id: usize = tokens.get(i).ok_or("cell id")?.parse().map_err(|_| "cell id")?;
                    ids.push(id);
                    i += 1;
                }
                raw.push(ids);
            }
            // CELL_TYPES may follow later; stash connectivity temporarily as elements with Hex8 placeholder.
            elements = raw
                .into_iter()
                .map(|nodes| Element {
                    etype: guess_type(nodes.len()),
                    nodes,
                })
                .collect();
            continue;
        }
        if key == "CELL_TYPES" {
            let n: usize = tokens.get(i + 1).ok_or("CELL_TYPES")?.parse().map_err(|_| "CELL_TYPES")?;
            i += 2;
            for k in 0..n {
                let code: i32 = tokens.get(i).ok_or("cell type")?.parse().map_err(|_| "cell type")?;
                i += 1;
                if let Some(el) = elements.get_mut(k) {
                    if let Some(t) = ElementType::from_vtk(code) {
                        el.etype = t;
                    }
                }
            }
            continue;
        }
        if key == "SCALARS" {
            let name = tokens.get(i + 1).unwrap_or(&"scalar").to_string();
            i += 2;
            // optional "float 1"
            if tokens.get(i).map(|s| s.parse::<f64>().is_err()).unwrap_or(false) {
                i += 1;
                if tokens.get(i).map(|s| s.parse::<usize>().is_ok()).unwrap_or(false) {
                    i += 1;
                }
            }
            if tokens.get(i).map(|s| s.eq_ignore_ascii_case("LOOKUP_TABLE")).unwrap_or(false) {
                i += 2;
            }
            let n = points.len();
            let mut vals = Vec::with_capacity(n);
            for _ in 0..n {
                vals.push(parse_f(tokens.get(i))?);
                i += 1;
            }
            scalars.push((name, vals));
            continue;
        }
        if key == "VECTORS" {
            let name = tokens.get(i + 1).unwrap_or(&"vector").to_string();
            i += 3;
            let n = points.len();
            let mut vals = Vec::with_capacity(n);
            for _ in 0..n {
                let x = parse_f(tokens.get(i))?;
                let y = parse_f(tokens.get(i + 1))?;
                let z = parse_f(tokens.get(i + 2))?;
                vals.push([x, y, z]);
                i += 3;
            }
            vectors.push((name, vals));
            continue;
        }
        i += 1;
    }

    if points.is_empty() {
        return Err("VTK file has no POINTS".into());
    }
    // Keep volumetric cells only.
    elements.retain(|el| {
        matches!(
            el.etype,
            ElementType::Hex8 | ElementType::Hex20 | ElementType::Tet4 | ElementType::Tet10
        ) && el.nodes.len() == el.etype.node_count()
    });

    let mut static_u = None;
    for (name, vals) in &vectors {
        let l = name.to_ascii_lowercase();
        if l.contains("disp") || l == "u" {
            static_u = Some(vals.clone());
        }
    }
    let mut static_vm = None;
    let mut static_mag = None;
    for (name, vals) in &scalars {
        let l = name.to_ascii_lowercase();
        if l.contains("von") || l.contains("mises") || l.contains("stress") {
            static_vm = Some(vals.clone());
        }
        if l.contains("disp") {
            static_mag = Some(vals.clone());
        }
    }
    let _ = static_mag;

    Ok(MeshImport {
        mesh: Mesh {
            nodes: points,
            elements,
        },
        displacement: static_u,
        von_mises: static_vm,
    })
}

pub struct MeshImport {
    pub mesh: Mesh,
    pub displacement: Option<Vec<[f64; 3]>>,
    pub von_mises: Option<Vec<f64>>,
}

fn guess_type(n: usize) -> ElementType {
    match n {
        4 => ElementType::Tet4,
        8 => ElementType::Hex8,
        10 => ElementType::Tet10,
        20 => ElementType::Hex20,
        _ => ElementType::Hex8,
    }
}

fn parse_f(tok: Option<&&str>) -> Result<f64, String> {
    tok.ok_or_else(|| "unexpected end of VTK file".to_string())?
        .parse()
        .map_err(|_| "invalid VTK number".to_string())
}

pub fn dataset_from_vtk(text: &str) -> Result<Dataset, String> {
    let imported = import_vtk(text)?;
    let mut data = Dataset {
        name: "Uploaded VTK".into(),
        mesh: imported.mesh,
        modes: Vec::new(),
        history: crate::dataset::History {
            crank_angle_deg: vec![0.0],
            time_s: vec![0.0],
            piston_pin_y_mm: vec![0.0],
            conrod_angle_deg: vec![0.0],
            crank_pin_x_mm: vec![0.0],
            crank_pin_y_mm: vec![0.0],
            modal_amplitudes_mm: vec![Vec::new()],
            gas_pressure_mpa: vec![0.0],
            bearing_force_n: vec![0.0],
            side_force_n: vec![0.0],
        },
        material: crate::fe::Material::default(),
        engine: crate::dataset::EngineSpec::default(),
        crown_nodes: Vec::new(),
        skirt_nodes: Vec::new(),
        static_displacement: imported.displacement,
        static_von_mises: imported.von_mises,
    };
    data.classify_regions();
    Ok(data)
}
