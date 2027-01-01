//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Standard Library======================================================
use std::sync::atomic::{AtomicU64, Ordering};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Number the Next New Mesh Gets=========================================================
static MESH_COUNTER: AtomicU64 = AtomicU64::new(1);

//==================================================================================================
// State
//==================================================================================================
// Declare a Silhouette Candidate Line between Two Columns of Faces=================================
/// A line that is drawn only while it is part of the outline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SilhouetteEdge {
    // Define the Two Ends of the Line as Indices into the Positions of the Mesh====================
    /// The two ends, as indices of corner points.
    pub ends: [u32; 2],

    // Define the Normals of the Face on Each Side of the Line======================================
    /// The normals of the faces on its two sides.
    pub normals: [[f32; 3]; 2],
}

// Declare a Model as Triangles with Their Normals and the Lines Drawn on Them======================
/// A model made of triangles and lines.
///
/// Start with [`get_empty_mesh`], or make one with
/// [`get_triangle_mesh`](super::triangle_mesh::get_triangle_mesh).
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh3D {
    // Define the Corner Points and Their Unit Normals in the Global Coordinates X Y Z in Meters====
    /// The corner points, in meters.
    pub positions: Vec<[f32; 3]>,

    // Define the Unit Normal of Every Corner Point=================================================
    /// The unit normal of every corner point.
    pub normals: Vec<[f32; 3]>,

    // Define the Color of Every Corner Point from 0 to 1 per Channel or None for the Flat Body=====
    /// The color of every corner point from 0 to 1, or an empty list for one color.
    pub colors: Vec<[f32; 3]>,

    // Define the Triangles Wound Counterclockwise Seen from outside================================
    /// The corners of every triangle, counterclockwise seen from outside.
    pub triangles: Vec<[u32; 3]>,

    // Define the Number of the Face Every Triangle Belongs To======================================
    /// The face number of every triangle.
    pub triangle_faces: Vec<u32>,

    // Define the Feature Lines and the Edge Number of Each Line====================================
    /// The two ends of every line, as indices of corner points.
    pub edges: Vec<[u32; 2]>,

    // Define the Number of Every Line==============================================================
    /// The number of every line.
    pub edge_ids: Vec<u32>,

    // Define the Lines That Are the Outline of the Model for Some Eye Positions====================
    /// The lines of a curved surface that are drawn only while they are part of the outline.
    pub silhouettes: Vec<SilhouetteEdge>,

    // Define the Smallest and Largest Corner of the Box around the Model===========================
    /// The smallest and the largest corner of the model. [`set_bounds`] finds them.
    pub bounds: ([f32; 3], [f32; 3]),

    // Define the Number of the Mesh Which Changes with Every New Mesh==============================
    /// A number of its own for every model. Take a new one from [`get_next_version`] after a
    /// change.
    pub version: u64,
}

//==================================================================================================
// Function Name: get_next_version
//   Description: Get the number of a new mesh which no other mesh of the program has.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A number no other model has.
pub fn get_next_version() -> u64 {
    MESH_COUNTER.fetch_add(1, Ordering::Relaxed)
}

//==================================================================================================
// Function Name: get_empty_mesh
//   Description: Create a model with no triangles and no lines numbered as a new mesh.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A model without triangles and lines.
pub fn get_empty_mesh() -> Mesh3D {
    Mesh3D {
        positions: Vec::new(),
        normals: Vec::new(),
        colors: Vec::new(),
        triangles: Vec::new(),
        triangle_faces: Vec::new(),
        edges: Vec::new(),
        edge_ids: Vec::new(),
        silhouettes: Vec::new(),
        bounds: ([0.0; 3], [0.0; 3]),
        version: get_next_version(),
    }
}

//==================================================================================================
// Function Name: push_triangle
//   Description: Add a triangle of a face wound to face the normal of its first corner.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Adds a triangle to a face.
///
/// It turns the triangle to the side of the normal of its first corner, and leaves it out when a
/// corner does not exist.
pub fn push_triangle(mesh: &mut Mesh3D, mut triangle: [u32; 3], face: u32) {
    // Leave Out a Triangle Whose Corners Are Not in the Mesh=======================================
    let corner = |slot: usize| mesh.positions.get(triangle[slot] as usize).copied();
    let (Some(p0), Some(p1), Some(p2)) = (corner(0), corner(1), corner(2)) else {
        return;
    };
    let Some(&normal) = mesh.normals.get(triangle[0] as usize) else {
        return;
    };
    let side_1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let side_2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let looks = [
        side_1[1] * side_2[2] - side_1[2] * side_2[1],
        side_1[2] * side_2[0] - side_1[0] * side_2[2],
        side_1[0] * side_2[1] - side_1[1] * side_2[0],
    ];
    if looks[0] * normal[0] + looks[1] * normal[1] + looks[2] * normal[2] < 0.0 {
        triangle.swap(1, 2);
    }
    mesh.triangles.push(triangle);
    mesh.triangle_faces.push(face);
}

//==================================================================================================
// Function Name: set_bounds
//   Description: Measure the box around the corner points of a model.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Finds the box around the model. Call it after the last point.
pub fn set_bounds(mesh: &mut Mesh3D) {
    // Leave Out the Points without a Usable Number=================================================
    let mut points = mesh
        .positions
        .iter()
        .filter(|p| p.iter().all(|x| x.is_finite()));
    if let Some(first) = points.next() {
        let (mut low, mut high) = (*first, *first);
        for point in points {
            for axis in 0..3 {
                low[axis] = low[axis].min(point[axis]);
                high[axis] = high[axis].max(point[axis]);
            }
        }
        mesh.bounds = (low, high);
    }
}
