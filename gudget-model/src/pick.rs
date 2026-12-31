//==================================================================================================
// Import
//==================================================================================================
// Import the Model the Camera and the Operations on Vectors========================================
use crate::camera::{Camera, FOV_Y, get_axes, get_eye, get_view_projection, transform};
use crate::mesh::Mesh3D;
use crate::vector::{cross, dot, normalize, sub};

//==================================================================================================
// Constants
//==================================================================================================
// Define How Close to a Line the Mouse Must Be to Pick It in Pixels================================
const EDGE_PICK_PIXELS: f64 = 8.0;

// Define the Depth Share by Which a Line May Lie behind the Picked Surface=========================
const HIDDEN_MARGIN: f64 = 0.02;

//==================================================================================================
// Function Name: get_pick_ray
//   Description: Get the eye ray through a normalized viewport point.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_pick_ray(camera: &Camera, aspect: f64, point: (f64, f64)) -> ([f64; 3], [f64; 3]) {
    let (right, up, forward) = get_axes(camera);
    let half = (0.5 * FOV_Y).tan();
    // Count from the Center of the View Which a Layer beside the Model May Have Shifted============
    let (x, y) = ((point.0 - camera.shift) * aspect * half, point.1 * half);
    let direction = [0, 1, 2].map(|k| forward[k] + x * right[k] + y * up[k]);
    (get_eye(camera), normalize(direction))
}

//==================================================================================================
// Function Name: get_nearest_face
//   Description: Find the face the ray meets first among the triangles facing the eye.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_nearest_face(mesh: &Mesh3D, origin: [f64; 3], direction: [f64; 3]) -> Option<(u32, f64)> {
    let mut nearest: Option<(u32, f64)> = None;
    for (triangle, &face) in mesh.triangles.iter().zip(&mesh.triangle_faces) {
        // Leave Out a Triangle Whose Corners Are Not in the Mesh===================================
        let [Some(a), Some(b), Some(c)] = triangle.map(|corner| {
            let position = mesh.positions.get(corner as usize)?;
            Some(position.map(f64::from))
        }) else {
            continue;
        };
        let (edge_1, edge_2) = (sub(b, a), sub(c, a));

        // Skip the Triangles Facing Away from the Eye==============================================
        let normal = cross(edge_1, edge_2);
        if dot(normal, direction) >= 0.0 {
            continue;
        }

        // Solve for the Distance and the Barycentric Coordinates===================================
        let pivot = cross(direction, edge_2);
        let determinant = dot(edge_1, pivot);
        if determinant.abs() < 1.0e-30 {
            continue;
        }
        let from_a = sub(origin, a);
        let u = dot(from_a, pivot) / determinant;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let second = cross(from_a, edge_1);
        let v = dot(direction, second) / determinant;
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        let distance = dot(edge_2, second) / determinant;
        if distance > 0.0 && nearest.is_none_or(|(_, best)| distance < best) {
            nearest = Some((face, distance));
        }
    }
    nearest
}

//==================================================================================================
// Function Name: get_nearest_edge
//   Description: Find the visible line nearest to the mouse on the screen.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_nearest_edge(
    mesh: &Mesh3D,
    camera: &Camera,
    pointer: ((f64, f64), f64, f64),
    surface: Option<f64>,
) -> Option<u32> {
    let (point, aspect, height) = pointer;
    let matrix = get_view_projection(camera, aspect);
    let to_pixels = |position: [f32; 3]| {
        let clip = transform(&matrix, position);
        (clip[3] > 1.0e-9).then(|| {
            (
                f64::from(clip[0] / clip[3]) * 0.5 * height * aspect,
                f64::from(clip[1] / clip[3]) * 0.5 * height,
            )
        })
    };
    let mouse = (point.0 * 0.5 * height * aspect, point.1 * 0.5 * height);
    let eye = get_eye(camera);
    let margin = HIDDEN_MARGIN * camera.distance;

    let mut best: Option<(u32, f64)> = None;
    for (line, &id) in mesh.edges.iter().zip(&mesh.edge_ids) {
        let [Some(&p), Some(&q)] = line.map(|end| mesh.positions.get(end as usize)) else {
            continue;
        };
        let (Some(start), Some(end)) = (to_pixels(p), to_pixels(q)) else {
            continue;
        };

        // Measure the Distance on the Screen from the Mouse to the Segment=========================
        let (dx, dy) = (end.0 - start.0, end.1 - start.1);
        let length_squared = dx * dx + dy * dy;
        let along = if length_squared > 0.0 {
            (((mouse.0 - start.0) * dx + (mouse.1 - start.1) * dy) / length_squared).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (nearest_x, nearest_y) = (start.0 + along * dx, start.1 + along * dy);
        let distance = (mouse.0 - nearest_x).hypot(mouse.1 - nearest_y);
        if distance > EDGE_PICK_PIXELS || best.is_some_and(|(_, found)| distance >= found) {
            continue;
        }

        // Skip a Line behind the Surface Seen under the Mouse======================================
        let on_line = [0, 1, 2].map(|k| f64::from(p[k]) + along * f64::from(q[k] - p[k]));
        let to_line = sub(on_line, eye);
        let seen_at = dot(to_line, to_line).sqrt();
        if surface.is_some_and(|hit| seen_at > hit + margin) {
            continue;
        }
        best = Some((id, distance));
    }
    best.map(|(id, _)| id)
}

//==================================================================================================
// Function Name: pick_face
//   Description: Find the face of the model under a normalized point of the view.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The number of the face at a point.
///
/// `point` runs from -1 to 1 across the view and up. `viewport` is the width of the view divided by
/// its height, and its height in pixels.
pub fn pick_face(
    mesh: &Mesh3D,
    camera: &Camera,
    point: (f64, f64),
    viewport: (f64, f64),
) -> Option<u32> {
    let (origin, direction) = get_pick_ray(camera, viewport.0, point);
    get_nearest_face(mesh, origin, direction).map(|(face, _)| face)
}

//==================================================================================================
// Function Name: pick_edge
//   Description: Find the visible line of the model near a normalized point of the view.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The number of the visible line near a point.
///
/// It takes the same arguments as [`pick_face`].
pub fn pick_edge(
    mesh: &Mesh3D,
    camera: &Camera,
    point: (f64, f64),
    viewport: (f64, f64),
) -> Option<u32> {
    let (aspect, height) = viewport;
    let (origin, direction) = get_pick_ray(camera, aspect, point);
    let surface = get_nearest_face(mesh, origin, direction).map(|(_, distance)| distance);
    get_nearest_edge(mesh, camera, (point, aspect, height), surface)
}

//==================================================================================================
// Function Name: pick_point
//   Description: Find the face and the position on it under a normalized point of the view.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The number of the face at a point and the position on it, in meters.
///
/// It takes the same arguments as [`pick_face`].
pub fn pick_point(
    mesh: &Mesh3D,
    camera: &Camera,
    point: (f64, f64),
    viewport: (f64, f64),
) -> Option<(u32, [f64; 3])> {
    let (origin, direction) = get_pick_ray(camera, viewport.0, point);
    let (face, distance) = get_nearest_face(mesh, origin, direction)?;
    Some((face, [0, 1, 2].map(|k| origin[k] + distance * direction[k])))
}
