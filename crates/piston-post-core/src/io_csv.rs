//! CSV time-history import and export.

use crate::dataset::{Dataset, History};

pub fn export_csv(data: &Dataset, crown_um: &[f32], skirt_um: &[f32]) -> String {
    let n_modes = data.modes.len();
    let mut out = String::from(
        "crank_angle_deg,time_s,piston_pin_y_mm,conrod_angle_deg,gas_pressure_mpa,bearing_force_n,side_force_n,peak_crown_um,peak_skirt_um",
    );
    for k in 0..n_modes {
        out.push_str(&format!(",eta{}_mm", k + 1));
    }
    out.push('\n');
    let n = data.history.frames();
    for i in 0..n {
        let eta = data.history.modal_amplitudes_mm.get(i);
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{}",
            get(&data.history.crank_angle_deg, i),
            get(&data.history.time_s, i),
            get(&data.history.piston_pin_y_mm, i),
            get(&data.history.conrod_angle_deg, i),
            get(&data.history.gas_pressure_mpa, i),
            get(&data.history.bearing_force_n, i),
            get(&data.history.side_force_n, i),
            crown_um.get(i).copied().unwrap_or(0.0),
            skirt_um.get(i).copied().unwrap_or(0.0),
        ));
        for k in 0..n_modes {
            let v = eta.and_then(|r| r.get(k)).copied().unwrap_or(0.0);
            out.push_str(&format!(",{v}"));
        }
        out.push('\n');
    }
    out
}

fn get(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(0.0)
}

/// Parse a time-history CSV. Recognised columns are matched by header name.
pub fn import_csv(text: &str) -> Result<History, String> {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let header = lines.next().ok_or("empty CSV")?;
    let cols: Vec<String> = split_csv(header)
        .into_iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .collect();
    if cols.is_empty() {
        return Err("CSV header is empty".into());
    }
    let idx = |names: &[&str]| -> Option<usize> {
        cols.iter().position(|c| names.iter().any(|n| c == n || c.contains(n)))
    };
    let i_ca = idx(&["crank_angle_deg", "crank_angle", "cad", "angle"]);
    let i_t = idx(&["time_s", "time"]);
    let i_y = idx(&["piston_pin_y_mm", "piston_y", "pin_y"]);
    let i_beta = idx(&["conrod_angle_deg", "conrod"]);
    let i_p = idx(&["gas_pressure_mpa", "pressure", "p_cyl"]);
    let i_b = idx(&["bearing_force_n", "bearing"]);
    let i_s = idx(&["side_force_n", "side_force", "side"]);
    let eta_cols: Vec<usize> = cols
        .iter()
        .enumerate()
        .filter(|(_, c)| c.starts_with("eta") || c.contains("modal"))
        .map(|(i, _)| i)
        .collect();

    let mut h = History::default();
    for (row_i, line) in lines.enumerate() {
        let cells = split_csv(line);
        let num = |ix: Option<usize>| -> f64 {
            ix.and_then(|i| cells.get(i))
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0.0)
        };
        let ca = if let Some(i) = i_ca {
            num(Some(i))
        } else {
            row_i as f64
        };
        h.crank_angle_deg.push(ca);
        h.time_s.push(num(i_t));
        h.piston_pin_y_mm.push(num(i_y));
        h.conrod_angle_deg.push(num(i_beta));
        h.gas_pressure_mpa.push(num(i_p));
        h.bearing_force_n.push(num(i_b));
        h.side_force_n.push(num(i_s));
        h.crank_pin_x_mm.push(0.0);
        h.crank_pin_y_mm.push(0.0);
        let mut eta = Vec::new();
        for &c in &eta_cols {
            eta.push(num(Some(c)));
        }
        h.modal_amplitudes_mm.push(eta);
    }
    if h.crank_angle_deg.is_empty() {
        return Err("CSV has no data rows".into());
    }
    Ok(h)
}

fn split_csv(line: &str) -> Vec<String> {
    line.split(',').map(|s| s.trim().to_string()).collect()
}

pub fn apply_csv_history(data: &mut Dataset, history: History) {
    // Keep mesh and modes; replace overlapping history channels when the CSV provides them.
    let n = history.frames();
    data.history.crank_angle_deg = history.crank_angle_deg;
    if history.time_s.iter().any(|v| *v != 0.0) {
        data.history.time_s = history.time_s;
    } else {
        data.history.time_s = (0..n).map(|i| i as f64).collect();
    }
    if history.gas_pressure_mpa.iter().any(|v| *v != 0.0) {
        data.history.gas_pressure_mpa = history.gas_pressure_mpa;
    }
    if history.bearing_force_n.iter().any(|v| *v != 0.0) {
        data.history.bearing_force_n = history.bearing_force_n;
    }
    if history.side_force_n.iter().any(|v| *v != 0.0) {
        data.history.side_force_n = history.side_force_n;
    }
    if history.piston_pin_y_mm.iter().any(|v| *v != 0.0) {
        data.history.piston_pin_y_mm = history.piston_pin_y_mm;
    }
    if history.conrod_angle_deg.iter().any(|v| *v != 0.0) {
        data.history.conrod_angle_deg = history.conrod_angle_deg;
    }
    let csv_modes = history
        .modal_amplitudes_mm
        .first()
        .map(|r| r.len())
        .unwrap_or(0);
    if csv_modes > 0 {
        data.history.modal_amplitudes_mm = history.modal_amplitudes_mm;
    } else {
        // Pad modal rows to the new frame count with zeros if the CSV has no eta columns.
        let m = data.modes.len();
        data.history.modal_amplitudes_mm = vec![vec![0.0; m]; n];
    }
    data.name = format!("{} + CSV history", data.name);
}
