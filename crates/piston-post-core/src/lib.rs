//! piston-post-core: modal superposition, FE field recovery, and CAE I/O.

pub mod dataset;
pub mod demo;
pub mod fe;
pub mod fields;
pub mod io_csv;
pub mod io_json;
pub mod io_vtk;
pub mod mesh;
pub mod session;
pub mod surface;

#[cfg(feature = "wasm")]
pub mod wasm_api;

pub use dataset::Dataset;
pub use demo::build_demo;
pub use fe::{uniaxial_bar_von_mises, Material, ALSI_E_MPA, ALSI_NU};
pub use session::Session;
