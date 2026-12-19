# piston-post

Rust + WebAssembly 3D CAE/MBD post-processor for flexible-piston single-cylinder engine results.

The app opens on a built-in fired demo: 86 × 86 mm bore/stroke, 145 mm conrod, 3000 rpm, 3.5 MPa peak pressure at 12° ATDC, four revolutions, and an AlSi HEX8 piston with four Craig–Bampton modes.

## System Architecture

![Rust CAE/MBD Whole-System Architecture](docs/figures/whole_system_architecture.svg)

This repository is part of a four-repository Rust CAE/MBD suite:

1. [rust-piston-cad](https://github.com/shvyac/rust-piston-cad) — Stage 1 — 3D parametric CAD
2. [rust-piston-mesher](https://github.com/shvyac/rust-piston-mesher) — Stage 2 — 3D hexahedral / tetrahedral mesher
3. [mbd-rust](https://github.com/shvyac/mbd-rust) — Stage 3 — 3D FE Craig–Bampton reduction and MBD solver
4. **[rust-piston-post](https://github.com/shvyac/rust-piston-post)** (this repository) — Stage 4 — 3D CAE/MBD post-processor

## Layout

- `crates/piston-post-core` — modal superposition, HEX8/HEX20/TET4/TET10 Von Mises recovery, JSON/VTK/CSV I/O, WASM bindings
- `web` — Three.js post-processor UI

## Develop

```bash
cargo test -p piston-post-core
cargo clippy -p piston-post-core --all-targets
wasm-pack build crates/piston-post-core --target web --release --out-dir ../../web/pkg -- --features wasm
npm install --prefix web
npm run build
npm run preview
```

## Result file

`solid_piston_results.json` uses millimetres, MPa, and newtons:

- `mesh.nodes`, `mesh.elements` (`hex8`, `hex20`, `tet4`, `tet10`)
- `modes[].shape` and `modes[].frequency_hz`
- `history.crank_angle_deg`, `modal_amplitudes_mm`, `gas_pressure_mpa`, `bearing_force_n`, `side_force_n`

VTK Legacy ASCII unstructured grids and CSV time histories can also be loaded. The current frame exports to VTK with displacement and Von Mises fields; the cycle summary exports to CSV.
