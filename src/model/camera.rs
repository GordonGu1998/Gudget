//==================================================================================================
// Import
//==================================================================================================
// Import the Operations on Vectors=================================================================
use super::vector::{cross, dot, normalize, rotate, scale, sub};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Matrix Type Stored by Columns in Column Row Order=====================================
/// A matrix of four columns with four rows each.
pub type Mat4 = [[f32; 4]; 4];

// Define the Opening Angle of the Camera from Top to Bottom in Radians=============================
/// Opening angle of the camera from top to bottom, in radians.
pub const FOV_Y: f64 = std::f64::consts::FRAC_PI_6;

// Define the Depth Bias of the Lines in Pixels of Depth at the Place of the Line===================
const LINE_BIAS_PIXELS: f64 = 2.5;

// Define the Default View Angles in Radians around Z and above the Horizon=========================
const DEFAULT_AZIMUTH: f64 = -0.85;
const DEFAULT_ELEVATION: f64 = 0.5;

// Define the Closest and Farthest the Eye Gets from the Target in Radii of the Model===============
const MIN_DISTANCE: f64 = 0.3;
const MAX_DISTANCE: f64 = 40.0;

// Define the Angle Turned per Drag Pixel in Radians and the Zoom per Wheel Step====================
const ORBIT_PER_PIXEL: f64 = 0.008;
const ZOOM_PER_STEP: f64 = 0.12;

//==================================================================================================
// State
//==================================================================================================
// Declare the Camera Orbiting a Target Point Turned Freely as a Trackball==========================
/// The camera, which turns freely around a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    // Define the Screen Frame in the World as Three Orthonormal Rows Right Up and Forward==========
    /// The directions to the right, up and forward on the screen, as unit vectors.
    pub orientation: [[f64; 3]; 3],

    // Define the Distance from the Target to the Eye in Meters=====================================
    /// Distance from the target to the eye, in meters.
    pub distance: f64,

    // Define the Point Looked At in Meters=========================================================
    /// The point the camera looks at, in meters.
    pub target: [f64; 3],

    // Define the Center and the Radius of the Sphere around the Model in Meters====================
    /// Center of the sphere around the model, in meters.
    pub center: [f64; 3],

    // Define the Radius of the Sphere around the Model=============================================
    /// Radius of the sphere around the model, in meters.
    pub radius: f64,

    // Define the Shift of the Center of the View along the Screen in Normalized Coordinates========
    /// How far the center of the view is moved to the side.
    ///
    /// It is counted in half widths of the view, and a negative value moves it to the left.
    pub shift: f64,
}

//==================================================================================================
// Function Name: get_fitted_camera
//   Description: Place the camera on the default view far enough that the sphere fills the view.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A camera that shows a whole model from the side and above.
///
/// `bounds` holds the smallest and the largest corner of the model.
pub fn get_fitted_camera(bounds: ([f32; 3], [f32; 3])) -> Camera {
    // Look at a Box of One Meter When the Bounds Hold No Usable Number=============================
    let (low, high) = if [bounds.0, bounds.1].iter().flatten().all(|x| x.is_finite()) {
        bounds
    } else {
        ([0.0; 3], [1.0; 3])
    };
    let target = [0, 1, 2].map(|axis| 0.5 * f64::from(low[axis] + high[axis]));
    let half = [0, 1, 2].map(|axis| 0.5 * f64::from(high[axis] - low[axis]));
    let radius = (half[0] * half[0] + half[1] * half[1] + half[2] * half[2])
        .sqrt()
        .max(1.0e-6);
    Camera {
        orientation: get_default_orientation(),
        distance: radius / (0.5 * FOV_Y).sin() * 1.05,
        target,
        center: target,
        radius,
        shift: 0.0,
    }
}

//==================================================================================================
// Function Name: get_default_orientation
//   Description: Get the screen frame of the default view from the side and above with Z up.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_default_orientation() -> [[f64; 3]; 3] {
    let (sin_a, cos_a) = DEFAULT_AZIMUTH.sin_cos();
    let (sin_e, cos_e) = DEFAULT_ELEVATION.sin_cos();
    let forward = [-cos_e * cos_a, -cos_e * sin_a, -sin_e];
    let right = normalize(cross(forward, [0.0, 0.0, 1.0]));
    [right, cross(right, forward), forward]
}

//==================================================================================================
// Function Name: get_axes
//   Description: Get the unit vectors of the screen in the world to the right up and forward.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The unit vectors to the right, up and forward on the screen.
pub fn get_axes(camera: &Camera) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let [right, up, forward] = camera.orientation;
    (right, up, forward)
}

//==================================================================================================
// Function Name: get_view_axes
//   Description: Get the screen unit vectors in the world as single precision rows.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The unit vectors to the right, up and forward on the screen, in single precision.
pub fn get_view_axes(camera: &Camera) -> [[f32; 3]; 3] {
    camera
        .orientation
        .map(|axis| axis.map(|value| value as f32))
}

//==================================================================================================
// Function Name: get_eye
//   Description: Get the position of the eye of the camera.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The position of the eye, in meters.
pub fn get_eye(camera: &Camera) -> [f64; 3] {
    let (_, _, forward) = get_axes(camera);
    [0, 1, 2].map(|axis| camera.target[axis] - camera.distance * forward[axis])
}

//==================================================================================================
// Function Name: get_clip_planes
//   Description: Get the distances of the near and far planes from the eye.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_clip_planes(camera: &Camera) -> (f64, f64) {
    // Reach behind the Model Also When the Target Was Moved Away from Its Center===================
    let offset = sub(camera.target, camera.center);
    let reach = dot(offset, offset).sqrt() + 2.0 * camera.radius;
    (
        (0.02 * camera.distance).max(1.0e-6),
        camera.distance + reach,
    )
}

//==================================================================================================
// Function Name: get_line_depth_bias
//   Description: Get the constant C of the depth bias that pulls lines toward the eye.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// How far lines are pulled toward the eye, so the faces do not cover them.
///
/// `height` is the height of the view in pixels.
pub fn get_line_depth_bias(camera: &Camera, height: f64) -> f32 {
    let (near, far) = get_clip_planes(camera);
    let slope = near * far / (far - near);
    (slope * LINE_BIAS_PIXELS * 2.0 * (0.5 * FOV_Y).tan() / height.max(1.0)) as f32
}

//==================================================================================================
// Function Name: get_view_projection
//   Description: Build the matrix taking world points to clip coordinates for a window.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The matrix from the coordinates of the model to clip coordinates.
///
/// `aspect` is the width of the view divided by its height.
pub fn get_view_projection(camera: &Camera, aspect: f64) -> Mat4 {
    // Build the View Matrix from the Axes of the Screen============================================
    let (right, up, forward) = get_axes(camera);
    let eye = get_eye(camera);
    let row = |axis: [f64; 3], sign: f64| {
        let shift = -sign * (axis[0] * eye[0] + axis[1] * eye[1] + axis[2] * eye[2]);
        [sign * axis[0], sign * axis[1], sign * axis[2], shift]
    };
    let rows = [row(right, 1.0), row(up, 1.0), row(forward, -1.0)];

    // Build the Projection from the Clipping Planes around the Model===============================
    let (near, far) = get_clip_planes(camera);
    let focal = 1.0 / (0.5 * FOV_Y).tan();
    let depth = far / (near - far);
    let projection_rows = [
        [focal / aspect, 0.0, -camera.shift, 0.0],
        [0.0, focal, 0.0, 0.0],
        [0.0, 0.0, depth, near * depth],
        [0.0, 0.0, -1.0, 0.0],
    ];

    // Multiply the Projection Rows by the View Rows Stored by Columns==============================
    let view_rows = [rows[0], rows[1], rows[2], [0.0, 0.0, 0.0, 1.0]];
    let mut matrix = [[0.0_f32; 4]; 4];
    for (r, projection_row) in projection_rows.iter().enumerate() {
        for c in 0..4 {
            let value: f64 = (0..4).map(|k| projection_row[k] * view_rows[k][c]).sum();
            matrix[c][r] = value as f32;
        }
    }
    matrix
}

//==================================================================================================
// Function Name: transform
//   Description: Take a point to clip coordinates by a matrix stored by columns.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Takes a point to clip coordinates.
pub fn transform(matrix: &Mat4, point: [f32; 3]) -> [f32; 4] {
    let mut result = [0.0; 4];
    for (r, slot) in result.iter_mut().enumerate() {
        *slot = matrix[0][r] * point[0]
            + matrix[1][r] * point[1]
            + matrix[2][r] * point[2]
            + matrix[3][r];
    }
    result
}

//==================================================================================================
// Function Name: orbit
//   Description: Turn the camera about the target by a mouse drag like a trackball.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Turns the camera around its target by a drag in pixels.
pub fn orbit(camera: &mut Camera, dx: f64, dy: f64) {
    let [right, up, forward] = camera.orientation;

    // Turn the Frame around the Up Axis of the Screen and Then around Its Right Axis===============
    let right = rotate(right, up, -dx * ORBIT_PER_PIXEL);
    let forward = rotate(forward, up, -dx * ORBIT_PER_PIXEL);
    let forward = rotate(forward, right, -dy * ORBIT_PER_PIXEL);

    // Make the Frame Orthonormal and Right Handed Again============================================
    let forward = normalize(forward);
    let right = normalize(sub(right, scale(forward, dot(right, forward))));
    camera.orientation = [right, cross(right, forward), forward];
}

//==================================================================================================
// Function Name: pan
//   Description: Slide the camera in the screen plane so the model follows the mouse.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Moves the camera by a drag in pixels, so the model follows the mouse.
///
/// `height` is the height of the view in pixels.
pub fn pan(camera: &mut Camera, dx: f64, dy: f64, height: f64) {
    let (right, up, _) = get_axes(camera);
    let scale = 2.0 * camera.distance * (0.5 * FOV_Y).tan() / height.max(1.0);
    for axis in 0..3 {
        camera.target[axis] += scale * (-dx * right[axis] + dy * up[axis]);
    }
}

//==================================================================================================
// Function Name: zoom
//   Description: Move the camera toward or away from the cursor point on the target plane.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Zooms toward the mouse. A positive number of `steps` zooms in.
///
/// `cursor` runs from -1 to 1 across the view and up. `aspect` is the width of the view divided by
/// its height.
pub fn zoom(camera: &mut Camera, steps: f64, cursor: (f64, f64), aspect: f64) {
    let old = camera.distance;
    let new = (old * (-steps * ZOOM_PER_STEP).exp())
        .max(MIN_DISTANCE * camera.radius)
        .min(MAX_DISTANCE * camera.radius);
    let (right, up, _) = get_axes(camera);
    let half = (0.5 * FOV_Y).tan();
    for axis in 0..3 {
        camera.target[axis] +=
            (right[axis] * cursor.0 * aspect + up[axis] * cursor.1) * half * (old - new);
    }
    camera.distance = new;
}
