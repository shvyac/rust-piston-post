//! Boundary surface and feature edges for WebGL rendering.

use std::collections::HashMap;

use crate::mesh::{ElementType, Mesh, HEX8_EDGES, HEX8_FACES, TET4_EDGES, TET4_FACES};

#[derive(Clone, Debug, Default)]
pub struct SurfaceTopo {
    /// Triangle indices into the nodal arrays, flat.
    pub triangles: Vec<u32>,
    /// Unique mesh edges, flat pairs.
    pub edges: Vec<u32>,
}

pub fn extract_surface(mesh: &Mesh) -> SurfaceTopo {
    let mut face_count: HashMap<Vec<usize>, (usize, Vec<usize>)> = HashMap::new();
    let mut edge_set: HashMap<(usize, usize), ()> = HashMap::new();

    for el in &mesh.elements {
        match el.etype {
            ElementType::Hex8 | ElementType::Hex20 => {
                if el.nodes.len() < 8 {
                    continue;
                }
                for face in HEX8_FACES {
                    let ids: Vec<usize> = face.iter().map(|&k| el.nodes[k]).collect();
                    let mut key = ids.clone();
                    key.sort_unstable();
                    face_count
                        .entry(key)
                        .and_modify(|e| e.0 += 1)
                        .or_insert((1, ids));
                }
                for e in HEX8_EDGES {
                    let a = el.nodes[e[0]];
                    let b = el.nodes[e[1]];
                    let key = if a < b { (a, b) } else { (b, a) };
                    edge_set.insert(key, ());
                }
            }
            ElementType::Tet4 | ElementType::Tet10 => {
                if el.nodes.len() < 4 {
                    continue;
                }
                for face in TET4_FACES {
                    let ids: Vec<usize> = face.iter().map(|&k| el.nodes[k]).collect();
                    let mut key = ids.clone();
                    key.sort_unstable();
                    face_count
                        .entry(key)
                        .and_modify(|e| e.0 += 1)
                        .or_insert((1, ids));
                }
                for e in TET4_EDGES {
                    let a = el.nodes[e[0]];
                    let b = el.nodes[e[1]];
                    let key = if a < b { (a, b) } else { (b, a) };
                    edge_set.insert(key, ());
                }
            }
        }
    }

    let mut triangles = Vec::new();
    for (_k, (count, ids)) in face_count {
        if count != 1 {
            continue;
        }
        if ids.len() == 4 {
            triangles.extend_from_slice(&[ids[0] as u32, ids[1] as u32, ids[2] as u32]);
            triangles.extend_from_slice(&[ids[0] as u32, ids[2] as u32, ids[3] as u32]);
        } else if ids.len() == 3 {
            triangles.extend_from_slice(&[ids[0] as u32, ids[1] as u32, ids[2] as u32]);
        }
    }

    let mut edges = Vec::with_capacity(edge_set.len() * 2);
    for (a, b) in edge_set.keys() {
        edges.push(*a as u32);
        edges.push(*b as u32);
    }

    SurfaceTopo { triangles, edges }
}
