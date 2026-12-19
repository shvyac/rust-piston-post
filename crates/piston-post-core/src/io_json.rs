//! mbd-rust `solid_piston_results.json` importer.

use serde_json::Value;

use crate::dataset::{Dataset, EngineSpec, History, ModeShape};
use crate::fe::Material;
use crate::mesh::{Element, ElementType, Mesh};

pub fn import_json(text: &str) -> Result<Dataset, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("JSON parse error: {e}"))?;
    let mesh = parse_mesh(&v)?;
    let modes = parse_modes(&v, mesh.nodes.len())?;
    let history = parse_history(&v, modes.len())?;
    let material = parse_material(&v);
    let engine = parse_engine(&v);
    let name = v
        .get("name")
        .and_then(|x| x.as_str())
        .unwrap_or("mbd-rust solid_piston_results")
        .to_string();
    let mut data = Dataset {
        name,
        mesh,
        modes,
        history,
        material,
        engine,
        crown_nodes: Vec::new(),
        skirt_nodes: Vec::new(),
        static_displacement: None,
        static_von_mises: None,
    };
    if let Some(regions) = v.get("regions") {
        data.crown_nodes = mask_from_ids(regions.get("crown_nodes"), data.mesh.nodes.len());
        data.skirt_nodes = mask_from_ids(regions.get("skirt_nodes"), data.mesh.nodes.len());
    }
    data.classify_regions();
    Ok(data)
}

pub fn export_json(data: &Dataset) -> Result<String, String> {
    let elements: Vec<Value> = data
        .mesh
        .elements
        .iter()
        .map(|el| {
            serde_json::json!({
                "type": el.etype.as_str(),
                "nodes": el.nodes,
            })
        })
        .collect();
    let modes: Vec<Value> = data
        .modes
        .iter()
        .map(|m| {
            serde_json::json!({
                "name": m.name,
                "frequency_hz": m.frequency_hz,
                "shape": m.shape,
            })
        })
        .collect();
    let doc = serde_json::json!({
        "format": "mbd-rust/solid_piston_results",
        "version": 1,
        "name": data.name,
        "units": {
            "length": "mm",
            "stress": "MPa",
            "pressure": "MPa",
            "force": "N",
            "angle": "deg"
        },
        "engine": {
            "bore_mm": data.engine.bore_mm,
            "stroke_mm": data.engine.stroke_mm,
            "conrod_mm": data.engine.conrod_mm,
            "rpm": data.engine.rpm,
            "peak_pressure_mpa": data.engine.peak_pressure_mpa,
            "peak_pressure_atdc_deg": data.engine.peak_pressure_atdc_deg,
            "revolutions": data.engine.revolutions
        },
        "material": {
            "name": "AlSi",
            "E_mpa": data.material.e_mpa,
            "nu": data.material.nu
        },
        "mesh": {
            "nodes": data.mesh.nodes,
            "elements": elements
        },
        "modes": modes,
        "history": {
            "crank_angle_deg": data.history.crank_angle_deg,
            "time_s": data.history.time_s,
            "piston_pin_y_mm": data.history.piston_pin_y_mm,
            "conrod_angle_deg": data.history.conrod_angle_deg,
            "crank_pin_x_mm": data.history.crank_pin_x_mm,
            "crank_pin_y_mm": data.history.crank_pin_y_mm,
            "modal_amplitudes_mm": data.history.modal_amplitudes_mm,
            "gas_pressure_mpa": data.history.gas_pressure_mpa,
            "bearing_force_n": data.history.bearing_force_n,
            "side_force_n": data.history.side_force_n
        }
    });
    serde_json::to_string(&doc).map_err(|e| e.to_string())
}

fn parse_mesh(v: &Value) -> Result<Mesh, String> {
    let mesh = v.get("mesh").unwrap_or(v);
    let nodes_v = mesh
        .get("nodes")
        .or_else(|| mesh.get("points"))
        .ok_or("JSON mesh is missing nodes")?;
    let nodes = parse_nodes(nodes_v)?;
    let elements = parse_elements(mesh)?;
    if nodes.is_empty() {
        return Err("JSON mesh has no nodes".into());
    }
    Ok(Mesh { nodes, elements })
}

fn parse_nodes(v: &Value) -> Result<Vec<[f64; 3]>, String> {
    let arr = v.as_array().ok_or("nodes must be an array")?;
    if arr.is_empty() {
        return Ok(Vec::new());
    }
    if arr[0].is_array() {
        let mut nodes = Vec::with_capacity(arr.len());
        for n in arr {
            let a = n.as_array().ok_or("node must be [x,y,z]")?;
            if a.len() < 3 {
                return Err("node must have 3 coordinates".into());
            }
            nodes.push([num(&a[0])?, num(&a[1])?, num(&a[2])?]);
        }
        return Ok(nodes);
    }
    // Flat xyzxyz...
    if arr.len() % 3 != 0 {
        return Err("flat node array length must be a multiple of 3".into());
    }
    let mut nodes = Vec::with_capacity(arr.len() / 3);
    for c in arr.chunks(3) {
        nodes.push([num(&c[0])?, num(&c[1])?, num(&c[2])?]);
    }
    Ok(nodes)
}

fn parse_elements(mesh: &Value) -> Result<Vec<Element>, String> {
    if let Some(arr) = mesh.get("elements").and_then(|x| x.as_array()) {
        let mut elements = Vec::with_capacity(arr.len());
        for el in arr {
            if let Some(obj) = el.as_object() {
                let ty = obj
                    .get("type")
                    .and_then(|x| x.as_str())
                    .and_then(ElementType::parse)
                    .unwrap_or(ElementType::Hex8);
                let nodes = obj
                    .get("nodes")
                    .or_else(|| obj.get("connectivity"))
                    .and_then(|x| x.as_array())
                    .ok_or("element missing nodes")?;
                let ids = nodes
                    .iter()
                    .map(|n| n.as_u64().map(|v| v as usize).ok_or_else(|| "bad node id".to_string()))
                    .collect::<Result<Vec<_>, _>>()?;
                elements.push(Element { etype: ty, nodes: ids });
            } else if let Some(ids_v) = el.as_array() {
                let ids = ids_v
                    .iter()
                    .map(|n| n.as_u64().map(|v| v as usize).ok_or_else(|| "bad node id".to_string()))
                    .collect::<Result<Vec<_>, _>>()?;
                let etype = match ids.len() {
                    4 => ElementType::Tet4,
                    8 => ElementType::Hex8,
                    10 => ElementType::Tet10,
                    20 => ElementType::Hex20,
                    _ => ElementType::Hex8,
                };
                elements.push(Element { etype, nodes: ids });
            }
        }
        return Ok(elements);
    }
    if let (Some(conn), Some(types)) = (
        mesh.get("connectivity").and_then(|x| x.as_array()),
        mesh.get("element_types").and_then(|x| x.as_array()),
    ) {
        let mut elements = Vec::new();
        for (c, t) in conn.iter().zip(types.iter()) {
            let ids = c
                .as_array()
                .ok_or("connectivity row")?
                .iter()
                .map(|n| n.as_u64().map(|v| v as usize).ok_or_else(|| "bad node id".to_string()))
                .collect::<Result<Vec<_>, _>>()?;
            let etype = t
                .as_str()
                .and_then(ElementType::parse)
                .or_else(|| t.as_i64().and_then(|c| ElementType::from_vtk(c as i32)))
                .unwrap_or(ElementType::Hex8);
            elements.push(Element { etype, nodes: ids });
        }
        return Ok(elements);
    }
    Err("JSON mesh is missing elements".into())
}

fn parse_modes(v: &Value, n_nodes: usize) -> Result<Vec<ModeShape>, String> {
    let Some(arr) = v.get("modes").and_then(|x| x.as_array()) else {
        return Ok(Vec::new());
    };
    let mut modes = Vec::new();
    for (k, m) in arr.iter().enumerate() {
        let name = m
            .get("name")
            .and_then(|x| x.as_str())
            .unwrap_or("mode")
            .to_string();
        let frequency_hz = m
            .get("frequency_hz")
            .or_else(|| m.get("freq_hz"))
            .and_then(|x| x.as_f64())
            .unwrap_or(0.0);
        let shape_v = m
            .get("shape")
            .or_else(|| m.get("displacements"))
            .or_else(|| m.get("phi"))
            .ok_or_else(|| format!("mode {k} is missing shape"))?;
        let mut shape = parse_nodes(shape_v)?;
        if shape.len() != n_nodes {
            return Err(format!(
                "mode {k} shape length {} != node count {n_nodes}",
                shape.len()
            ));
        }
        let _ = &mut shape;
        modes.push(ModeShape {
            name,
            frequency_hz,
            shape,
        });
    }
    Ok(modes)
}

fn parse_history(v: &Value, n_modes: usize) -> Result<History, String> {
    let h = v.get("history").or_else(|| v.get("time_history")).unwrap_or(v);
    let crank = f64_list(h, &["crank_angle_deg", "crank_angle", "cad"]);
    let n = crank.len();
    if n == 0 {
        // Static mesh with no history: one dummy frame.
        return Ok(History {
            crank_angle_deg: vec![0.0],
            time_s: vec![0.0],
            piston_pin_y_mm: vec![0.0],
            conrod_angle_deg: vec![0.0],
            crank_pin_x_mm: vec![0.0],
            crank_pin_y_mm: vec![0.0],
            modal_amplitudes_mm: vec![vec![0.0; n_modes]],
            gas_pressure_mpa: vec![0.0],
            bearing_force_n: vec![0.0],
            side_force_n: vec![0.0],
        });
    }
    let mut modal = Vec::new();
    if let Some(rows) = h
        .get("modal_amplitudes_mm")
        .or_else(|| h.get("modal_amplitudes"))
        .or_else(|| h.get("eta"))
        .and_then(|x| x.as_array())
    {
        for row in rows {
            let vals = row
                .as_array()
                .ok_or("modal amplitude row must be an array")?
                .iter()
                .map(num)
                .collect::<Result<Vec<_>, _>>()?;
            modal.push(vals);
        }
    } else {
        modal = vec![vec![0.0; n_modes]; n];
    }
    if modal.len() != n {
        return Err("modal amplitude history length does not match crank angle".into());
    }
    Ok(History {
        crank_angle_deg: crank,
        time_s: pad(f64_list(h, &["time_s", "time"]), n),
        piston_pin_y_mm: pad(f64_list(h, &["piston_pin_y_mm", "piston_y_mm", "piston_y"]), n),
        conrod_angle_deg: pad(f64_list(h, &["conrod_angle_deg", "conrod_angle"]), n),
        crank_pin_x_mm: pad(f64_list(h, &["crank_pin_x_mm", "crank_x"]), n),
        crank_pin_y_mm: pad(f64_list(h, &["crank_pin_y_mm", "crank_y"]), n),
        modal_amplitudes_mm: modal,
        gas_pressure_mpa: pad(f64_list(h, &["gas_pressure_mpa", "pressure_mpa", "pressure"]), n),
        bearing_force_n: pad(f64_list(h, &["bearing_force_n", "bearing_force"]), n),
        side_force_n: pad(f64_list(h, &["side_force_n", "side_force"]), n),
    })
}

fn parse_material(v: &Value) -> Material {
    let m = v.get("material");
    Material {
        e_mpa: m
            .and_then(|x| x.get("E_mpa").or_else(|| x.get("E")))
            .and_then(|x| x.as_f64())
            .unwrap_or(crate::fe::ALSI_E_MPA),
        nu: m
            .and_then(|x| x.get("nu"))
            .and_then(|x| x.as_f64())
            .unwrap_or(crate::fe::ALSI_NU),
    }
}

fn parse_engine(v: &Value) -> EngineSpec {
    let mut e = EngineSpec::default();
    if let Some(o) = v.get("engine") {
        e.bore_mm = o.get("bore_mm").and_then(|x| x.as_f64()).unwrap_or(e.bore_mm);
        e.stroke_mm = o.get("stroke_mm").and_then(|x| x.as_f64()).unwrap_or(e.stroke_mm);
        e.conrod_mm = o.get("conrod_mm").and_then(|x| x.as_f64()).unwrap_or(e.conrod_mm);
        e.rpm = o.get("rpm").and_then(|x| x.as_f64()).unwrap_or(e.rpm);
        e.peak_pressure_mpa = o
            .get("peak_pressure_mpa")
            .and_then(|x| x.as_f64())
            .unwrap_or(e.peak_pressure_mpa);
        e.peak_pressure_atdc_deg = o
            .get("peak_pressure_atdc_deg")
            .and_then(|x| x.as_f64())
            .unwrap_or(e.peak_pressure_atdc_deg);
        e.revolutions = o
            .get("revolutions")
            .and_then(|x| x.as_f64())
            .unwrap_or(e.revolutions);
    }
    e
}

fn f64_list(h: &Value, keys: &[&str]) -> Vec<f64> {
    for k in keys {
        if let Some(arr) = h.get(*k).and_then(|x| x.as_array()) {
            return arr.iter().filter_map(|x| x.as_f64()).collect();
        }
    }
    Vec::new()
}

fn pad(mut v: Vec<f64>, n: usize) -> Vec<f64> {
    if v.len() < n {
        v.resize(n, 0.0);
    }
    v
}

fn num(v: &Value) -> Result<f64, String> {
    v.as_f64()
        .or_else(|| v.as_i64().map(|i| i as f64))
        .ok_or_else(|| "expected number".into())
}

fn mask_from_ids(v: Option<&Value>, n: usize) -> Vec<bool> {
    let mut mask = vec![false; n];
    if let Some(arr) = v.and_then(|x| x.as_array()) {
        for id in arr {
            if let Some(i) = id.as_u64() {
                if (i as usize) < n {
                    mask[i as usize] = true;
                }
            }
        }
    }
    mask
}
