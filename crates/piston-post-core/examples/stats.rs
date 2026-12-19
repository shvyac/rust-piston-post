use piston_post_core::Session;

fn main() {
    let s = Session::demo();
    println!("nodes {}", s.data.mesh.node_count());
    println!("elements {}", s.data.mesh.element_count());
    println!("modes {}", s.data.modes.len());
    println!("frames {}", s.frame_count());
    println!("peak_disp_um {:.3}", s.extrema.peak_disp_um);
    println!("peak_vm_mpa {:.3}", s.extrema.peak_vm_mpa);
    println!("mag_max {:.3}", s.extrema.mag_max);
    println!("vm_max {:.3}", s.extrema.vm_max);
    let peak_p = s
        .data
        .history
        .gas_pressure_mpa
        .iter()
        .cloned()
        .fold(0.0, f64::max);
    println!("peak_pressure_mpa {:.3}", peak_p);
    for (i, m) in s.data.modes.iter().enumerate() {
        println!("mode{} {} {:.1} Hz", i + 1, m.name, m.frequency_hz);
    }
}
