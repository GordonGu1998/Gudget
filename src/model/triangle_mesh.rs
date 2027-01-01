//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Standard Library======================================================
use std::collections::HashMap;

// Import the Vector Functions from the Vector Module===============================================
use super::vector::{cross, dot, normalize, sub};

// Import the Mesh from the Mesh Module=============================================================
use super::mesh::{Mesh3D, SilhouetteEdge, get_empty_mesh, set_bounds};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Cosine of the Angle of 30 Degrees between Two Pieces That Is a Sharp Edge=============
const SHARP_COSINE: f64 = 0.866;

// Define the Cosine of the Angle between Two Pieces of the Same Flat Face==========================
const FLAT_COSINE: f64 = 1.0 - 1.0e-7;

//==================================================================================================
// Function Name: get_triangle_mesh
//   Description: Make a mesh with smooth normals and sharp lines from loose triangles.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Makes a model from loose triangles, with smooth surfaces and lines at sharp edges.
///
/// Give the corners in meters and counterclockwise seen from outside. Triangles that share a corner
/// must use exactly the same numbers for it.
pub fn get_triangle_mesh(triangles: &[[[f64; 3]; 3]]) -> Mesh3D {
    let mut mesh = get_empty_mesh();

    // Leave Out the Triangles without an Area or without a Usable Number===========================
    let triangles: Vec<[[f64; 3]; 3]> = triangles
        .iter()
        .filter(|[a, b, c]| a != b && b != c && c != a)
        .filter(|corners| corners.iter().flatten().all(|x| x.is_finite()))
        .copied()
        .collect();

    // Number the Points and Find the Normal and the Area of Every Triangle=========================
    let mut numbers: HashMap<[u64; 3], u32> = HashMap::with_capacity(triangles.len());
    let corners: Vec<[u32; 3]> = triangles
        .iter()
        .map(|triangle| {
            triangle.map(|point| {
                let next = numbers.len() as u32;
                *numbers
                    .entry(point.map(|x| (x + 0.0).to_bits()))
                    .or_insert(next)
            })
        })
        .collect();
    let areas: Vec<[f64; 3]> = triangles
        .iter()
        .map(|[a, b, c]| cross(sub(*b, *a), sub(*c, *a)))
        .collect();
    let normals: Vec<[f64; 3]> = areas.iter().map(|&area| normalize(area)).collect();

    // List the Triangles around Every Point One Point after the Other==============================
    let mut starts = vec![0_usize; numbers.len() + 1];
    for &point in corners.iter().flatten() {
        starts[point as usize + 1] += 1;
    }
    for k in 1..starts.len() {
        starts[k] += starts[k - 1];
    }
    let mut filled = starts.clone();
    let mut around = vec![0_usize; 3 * triangles.len()];
    for (index, points) in corners.iter().enumerate() {
        for &point in points {
            around[filled[point as usize]] = index;
            filled[point as usize] += 1;
        }
    }

    // Give Every Corner the Mean Normal of the Triangles It Meets without a Sharp Edge=============
    let mut placed = vec![[0_u32; 3]; triangles.len()];
    for point in 0..numbers.len() {
        let near = &around[starts[point]..starts[point + 1]];
        let first = mesh.positions.len();
        for &index in near {
            let sum = near
                .iter()
                .filter(|&&other| dot(normals[index], normals[other]) > SHARP_COSINE)
                .fold([0.0; 3], |sum: [f64; 3], &other| {
                    std::array::from_fn(|c| sum[c] + areas[other][c])
                });
            let normal = normalize(sum).map(|x| x as f32);
            let slot = corners[index]
                .iter()
                .position(|&corner| corner as usize == point)
                .unwrap_or(0);
            let known = mesh.normals[first..].iter().position(|n| *n == normal);
            placed[index][slot] = match known {
                Some(k) => (first + k) as u32,
                None => {
                    mesh.positions
                        .push(triangles[index][slot].map(|x| x as f32));
                    mesh.normals.push(normal);
                    (mesh.positions.len() - 1) as u32
                }
            };
        }
    }

    // Draw a Line Where Two Triangles Meet at a Sharp Edge and Maybe Where They Bend===============
    let mut open: HashMap<(u32, u32), usize> = HashMap::with_capacity(2 * triangles.len());
    for (index, points) in corners.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (points[k], points[(k + 1) % 3]);
            let Some(other) = open.remove(&(b, a)) else {
                open.insert((a, b), index);
                continue;
            };
            let ends = [placed[index][k], placed[index][(k + 1) % 3]];
            let cosine = dot(normals[index], normals[other]);
            if cosine <= SHARP_COSINE {
                mesh.edges.push(ends);
                mesh.edge_ids.push(0);
            } else if cosine < FLAT_COSINE {
                mesh.silhouettes.push(SilhouetteEdge {
                    ends,
                    normals: [index, other].map(|side| normals[side].map(|x| x as f32)),
                });
            }
        }
    }
    mesh.triangle_faces = vec![0; placed.len()];
    mesh.triangles = placed;
    set_bounds(&mut mesh);
    mesh
}
