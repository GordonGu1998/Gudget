//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Rayon Library=========================================================
use rayon::prelude::*;

// Import the Matrix and the Camera Functions=======================================================
use crate::camera::{
    Camera, Mat4, get_eye, get_line_depth_bias, get_view_axes, get_view_projection, transform,
};

// Import the Model and Its Colors==================================================================
use crate::highlight::{Highlights, ModelColors};
use crate::mesh::Mesh3D;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Studio Light Fixed to the Screen with the Base Sky and Key Fill Weights===============
/// Share of the light that reaches every face.
pub const LIGHT_AMBIENT: f32 = 0.30;
// Define the Share of the Light from above---------------------------------------------------------
/// Share of the light from above.
pub const LIGHT_SKY: f32 = 0.10;
// Define the Share of the Main Light---------------------------------------------------------------
/// Share of the main light.
pub const LIGHT_KEY: f32 = 0.55;
// Define the Share of the Light That Brightens the Shadows-----------------------------------------
/// Share of the light that brightens the shadows.
pub const LIGHT_FILL: f32 = 0.18;
// Define the Direction to the Main Light-----------------------------------------------------------
/// Direction to the main light, to the right, up and toward the user.
pub const KEY_DIRECTION: [f32; 3] = [-0.4009, 0.5513, 0.7317];
// Define the Direction to the Light That Brightens the Shadows-------------------------------------
/// Direction to the light that brightens the shadows, to the right, up and toward the user.
pub const FILL_DIRECTION: [f32; 3] = [0.6524, -0.1506, 0.7428];

// Define the Number of Rows of Pixels a Parallel Task Draws========================================
const BAND_ROWS: usize = 16;

// Define the Share of the Studio Light That a Model Colored per Corner Takes=======================
/// Share of the light a model with a color per corner point takes, so its colors stay true.
pub const COLOR_SHADE_SHARE: f32 = 0.25;

// Define the Highlight Share of a Face and the Width Factor of a Highlighted Line==================
/// Share of its own color in a face that stands out.
pub const TINT_SHARE: f32 = 0.7;
// Define How Many Times Wider a Line That Stands Out Is Drawn--------------------------------------
/// How many times wider a line that stands out is drawn.
pub const EMPHASIS_WIDTH: f32 = 2.0;

//==================================================================================================
// State
//==================================================================================================
// Declare Triangles by Their Corner Positions and Normals and the Corners of Each==================
#[derive(Debug, Clone, Copy)]
struct TriangleSet<'a> {
    // Define the Place of Every Corner=============================================================
    positions: &'a [[f32; 3]],

    // Define the Direction of the Surface at Every Corner==========================================
    normals: &'a [[f32; 3]],

    // Define the Color of Every Corner=============================================================
    colors: &'a [[f32; 3]],

    // Define the Corners of Every Triangle=========================================================
    triangles: &'a [[u32; 3]],
}

// Declare a Corner of a Triangle in Clip Coordinates with the Light It Gets========================
#[derive(Debug, Clone, Copy)]
struct ClipCorner {
    // Define the Place before the Perspective======================================================
    position: [f32; 4],

    // Define the Brightness from 0 to 1============================================================
    light: f32,

    // Define the Color from 0 to 1=================================================================
    color: [f32; 3],
}

// Declare a Triangle in Pixels with What Is Needed to Draw It======================================
#[derive(Debug, Clone, Copy)]
struct ScreenTriangle {
    // Define the One Color of the Triangle=========================================================
    color: [u8; 3],

    // Define the Columns of the Corners============================================================
    x: [f32; 3],

    // Define the Rows of the Corners===============================================================
    y: [f32; 3],

    // Define the Depths of the Corners=============================================================
    depth: [f32; 3],

    // Define the Perspective of the Corners========================================================
    inverse_w: [f32; 3],

    // Define the Brightness with the Perspective===================================================
    light_over_w: [f32; 3],

    // Define the Colors with the Perspective=======================================================
    color_over_w: Option<[[f32; 3]; 3]>,

    // Define the First Row It Covers===============================================================
    first_row: usize,

    // Define the Last Row It Covers================================================================
    last_row: usize,
}

// Declare a Line in Clip Coordinates===============================================================
#[derive(Debug, Clone, Copy)]
pub(crate) struct ClipLine {
    // Define the Start before the Perspective======================================================
    pub(crate) start: [f32; 4],

    // Define the End before the Perspective========================================================
    pub(crate) end: [f32; 4],

    // Define the Color of a Highlighted Line or None for a Line in the Color of the Lines==========
    pub(crate) color: Option<[u8; 3]>,
}

// Declare a Line in Pixels with Its Half Width and the Rows and Columns It Touches=================
#[derive(Debug, Clone, Copy)]
struct ScreenLine {
    // Define the Color When It Is Not the Usual One================================================
    color: Option<[u8; 3]>,

    // Define the Start with Its Depth==============================================================
    start: (f32, f32, f32),

    // Define the End with Its Depth================================================================
    end: (f32, f32, f32),

    // Define the Half of the Width=================================================================
    half_width: f32,

    // Define the First Row It Covers===============================================================
    first_row: usize,

    // Define the Last Row It Covers================================================================
    last_row: usize,

    // Define the First Column It Covers============================================================
    first_column: usize,

    // Define the Last Column It Covers=============================================================
    last_column: usize,
}

//==================================================================================================
// Function Name: get_light
//   Description: Calculate the studio light a face gets from its normal in the screen frame.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_light(normal: [f32; 3], axes: &[[f32; 3]; 3]) -> f32 {
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let [right, up, forward] = *axes;
    let seen = [dot(normal, right), dot(normal, up), -dot(normal, forward)];
    let key = dot(seen, KEY_DIRECTION).max(0.0);
    let fill = dot(seen, FILL_DIRECTION).max(0.0);
    (LIGHT_AMBIENT + LIGHT_SKY * seen[1] + LIGHT_KEY * key + LIGHT_FILL * fill).clamp(0.0, 1.0)
}

//==================================================================================================
// Function Name: get_silhouette_lines
//   Description: Find the lines of the model that are its outline seen from the eye.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_silhouette_lines(mesh: &Mesh3D, eye: [f32; 3]) -> Vec<[u32; 2]> {
    mesh.silhouettes
        .iter()
        .filter(|edge| {
            let [Some(a), Some(b)] = edge.ends.map(|end| mesh.positions.get(end as usize)) else {
                return false;
            };
            let to_eye = [0, 1, 2].map(|k| eye[k] - 0.5 * (a[k] + b[k]));
            let facing = |normal: [f32; 3]| {
                normal[0] * to_eye[0] + normal[1] * to_eye[1] + normal[2] * to_eye[2]
            };
            facing(edge.normals[0]) * facing(edge.normals[1]) < 0.0
        })
        .map(|edge| edge.ends)
        .collect()
}

//==================================================================================================
// Function Name: get_clip_lines
//   Description: Collect the lines drawn on the model in clip coordinates.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn get_clip_lines(
    mesh: &Mesh3D,
    matrix: &Mat4,
    eye: [f32; 3],
    highlights: &Highlights,
) -> Vec<ClipLine> {
    let outline = get_silhouette_lines(mesh, eye);
    let colors = mesh
        .edge_ids
        .iter()
        .map(|&id| highlights.edge(id))
        .chain(std::iter::repeat(None));
    mesh.edges
        .iter()
        .chain(outline.iter())
        .zip(colors)
        .filter_map(|(ends, color)| {
            let [Some(&start), Some(&end)] = ends.map(|end| mesh.positions.get(end as usize))
            else {
                return None;
            };
            clip_line(transform(matrix, start), transform(matrix, end), color)
        })
        .collect()
}

//==================================================================================================
// Function Name: get_triangle_colors
//   Description: Get the body color of every triangle with highlights mixed in.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_triangle_colors(mesh: &Mesh3D, body: [u8; 3], highlights: &Highlights) -> Vec<[u8; 3]> {
    mesh.triangle_faces
        .iter()
        .map(|&face| match highlights.face(face) {
            Some(tint) => [0, 1, 2].map(|k| {
                (f32::from(body[k]) * (1.0 - TINT_SHARE) + f32::from(tint[k]) * TINT_SHARE) as u8
            }),
            None => body,
        })
        .collect()
}

//==================================================================================================
// Function Name: get_model_image
//   Description: Draw the model with a depth buffer on the processor in parallel bands.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Draws a model on the processor, with four bytes per pixel.
///
/// `line_width` and `size` are in pixels. `supersample` draws at twice the size first for smooth
/// edges.
pub fn get_model_image(
    mesh: &Mesh3D,
    camera: &Camera,
    colors: ModelColors,
    line_width: f32,
    size: (usize, usize),
    supersample: bool,
    highlights: &Highlights,
) -> Vec<u8> {
    let scale = if supersample { 2 } else { 1 };
    let (out_width, out_height) = (size.0.max(1), size.1.max(1));
    let (width, height) = (out_width * scale, out_height * scale);
    let matrix = get_view_projection(camera, width as f64 / height as f64);
    let eye = get_eye(camera).map(|value| value as f32);

    // Take the Triangles and the Lines to Pixels and Sort Them into the Bands They Touch===========
    let triangle_colors = get_triangle_colors(mesh, colors.body, highlights);
    let axes = get_view_axes(camera);
    let mut triangles = get_screen_triangles(
        TriangleSet {
            positions: &mesh.positions,
            normals: &mesh.normals,
            colors: &mesh.colors,
            triangles: &mesh.triangles,
        },
        &matrix,
        (&axes, &triangle_colors),
        (width, height),
    );

    // Add the Solids Drawn in the Same Pass as the Model===========================================
    let solids = &highlights.solids;
    triangles.extend(get_screen_triangles(
        TriangleSet {
            positions: &solids.positions,
            normals: &solids.normals,
            colors: &[],
            triangles: &solids.triangles,
        },
        &matrix,
        (&axes, &solids.colors),
        (width, height),
    ));
    let half_width = 0.5 * line_width.max(1.0) * scale as f32;
    let lines = get_screen_lines(
        &get_clip_lines(mesh, &matrix, eye, highlights),
        (width, height),
        (half_width, get_line_depth_bias(camera, height as f64)),
    );
    let band_count = height.div_ceil(BAND_ROWS);
    let mut triangle_bins: Vec<Vec<u32>> = vec![Vec::new(); band_count];
    let mut line_bins: Vec<Vec<u32>> = vec![Vec::new(); band_count];
    for (index, triangle) in triangles.iter().enumerate() {
        let (first, last) = (
            triangle.first_row / BAND_ROWS,
            triangle.last_row / BAND_ROWS,
        );
        for bin in &mut triangle_bins[first..=last] {
            bin.push(index as u32);
        }
    }
    for (index, line) in lines.iter().enumerate() {
        let (first, last) = (line.first_row / BAND_ROWS, line.last_row / BAND_ROWS);
        for bin in &mut line_bins[first..=last] {
            bin.push(index as u32);
        }
    }

    // Draw Every Band into Its Own Buffers and Resolve It into Its Rows of the Image===============
    let background = [
        colors.background[0],
        colors.background[1],
        colors.background[2],
        255,
    ];
    let mut image = vec![0_u8; out_width * out_height * 4];
    image
        .par_chunks_mut(out_width * 4 * (BAND_ROWS / scale))
        .enumerate()
        .for_each_init(
            || {
                (
                    vec![0_u8; width * BAND_ROWS * 4],
                    vec![0.0_f32; width * BAND_ROWS],
                    background.repeat(width),
                )
            },
            |(color_buffer, depth_buffer, background_row), (band, image_rows)| {
                let rows = image_rows.len() / (out_width * 4) * scale;
                let color_rows = &mut color_buffer[..width * rows * 4];
                let depth_rows = &mut depth_buffer[..width * rows];
                color_rows
                    .chunks_exact_mut(width * 4)
                    .for_each(|row| row.copy_from_slice(background_row));
                depth_rows.fill(f32::INFINITY);
                let band_start = (band * BAND_ROWS, width);
                for &index in &triangle_bins[band] {
                    draw_triangle(
                        &triangles[index as usize],
                        band_start,
                        (&mut *color_rows, &mut *depth_rows),
                    );
                }
                for &index in &line_bins[band] {
                    draw_line(
                        &lines[index as usize],
                        band_start,
                        colors.line,
                        (&mut *color_rows, &*depth_rows),
                    );
                }
                resolve_band(color_rows, width, scale, image_rows);
            },
        );
    image
}

//==================================================================================================
// Function Name: resolve_band
//   Description: Write the rows of a band into the rows of the image.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn resolve_band(color_rows: &[u8], width: usize, scale: usize, image_rows: &mut [u8]) {
    if scale == 1 {
        image_rows.copy_from_slice(color_rows);
        return;
    }
    let out_row_bytes = width / 2 * 4;
    for (out_row, rows) in image_rows
        .chunks_exact_mut(out_row_bytes)
        .zip(color_rows.chunks_exact(width * 8))
    {
        let (upper, lower) = rows.split_at(width * 4);
        let (out_pixels, _) = out_row.as_chunks_mut::<4>();
        let (upper_pairs, _) = upper.as_chunks::<8>();
        let (lower_pairs, _) = lower.as_chunks::<8>();
        for ((out, a), b) in out_pixels.iter_mut().zip(upper_pairs).zip(lower_pairs) {
            for channel in 0..4 {
                let sum = u16::from(a[channel])
                    + u16::from(a[channel + 4])
                    + u16::from(b[channel])
                    + u16::from(b[channel + 4]);
                out[channel] = ((sum + 2) >> 2) as u8;
            }
        }
    }
}

//==================================================================================================
// Function Name: get_screen_triangles
//   Description: Take the triangles of the mesh to pixels.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_screen_triangles(
    set: TriangleSet<'_>,
    matrix: &Mat4,
    shading: (&[[f32; 3]; 3], &[[u8; 3]]),
    size: (usize, usize),
) -> Vec<ScreenTriangle> {
    let (axes, triangle_colors) = shading;

    // Transform and Light Every Corner Once with the Screen Fixed Light============================
    let corners: Vec<ClipCorner> = set
        .positions
        .par_iter()
        .zip(set.normals)
        .enumerate()
        .map(|(index, (&point, &normal))| ClipCorner {
            position: transform(matrix, point),
            light: get_light(normal, axes),
            color: set.colors.get(index).copied().unwrap_or([0.0; 3]),
        })
        .collect();
    let has_colors = !set.colors.is_empty();

    // Cull Cut and Project the Triangles in Parallel===============================================
    let (width, height) = (size.0 as f32, size.1 as f32);
    set.triangles
        .par_iter()
        .zip(triangle_colors.par_iter())
        .filter_map(|(triangle, color)| {
            // Leave Out a Triangle Whose Corners Are Not in the Mesh===============================
            let [Some(&a), Some(&b), Some(&c)] = triangle.map(|index| corners.get(index as usize))
            else {
                return None;
            };
            Some(([a, b, c], *color))
        })
        .flat_map_iter(|(triangle, color)| {
            let (clipped, count) = clip_triangle(triangle);
            (1..count.saturating_sub(1)).filter_map(move |slot| {
                project_triangle(
                    [clipped[0], clipped[slot], clipped[slot + 1]],
                    (color, has_colors),
                    (width, height),
                )
            })
        })
        .collect()
}

//==================================================================================================
// Function Name: project_triangle
//   Description: Divide a triangle by w and take it to pixels or discard it.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn project_triangle(
    corners: [ClipCorner; 3],
    (color, has_colors): ([u8; 3], bool),
    size: (f32, f32),
) -> Option<ScreenTriangle> {
    let (width, height) = size;
    let mut triangle = ScreenTriangle {
        color,
        x: [0.0; 3],
        y: [0.0; 3],
        depth: [0.0; 3],
        inverse_w: [0.0; 3],
        light_over_w: [0.0; 3],
        color_over_w: has_colors.then_some([[0.0; 3]; 3]),
        first_row: 0,
        last_row: 0,
    };
    let mut ndc = [[0.0_f32; 2]; 3];
    for (slot, corner) in corners.iter().enumerate() {
        let [x, y, z, w] = corner.position;
        let inverse = 1.0 / w;
        ndc[slot] = [x * inverse, y * inverse];
        triangle.x[slot] = (0.5 + 0.5 * ndc[slot][0]) * width;
        triangle.y[slot] = (0.5 - 0.5 * ndc[slot][1]) * height;
        triangle.depth[slot] = z * inverse;
        triangle.inverse_w[slot] = inverse;
        triangle.light_over_w[slot] = corner.light * inverse;
        if let Some(colors) = &mut triangle.color_over_w {
            colors[slot] = corner.color.map(|channel| channel * inverse);
        }
    }

    // Cull the Faces Wound Clockwise and the Degenerate Ones in Normalized Coordinates=============
    let area = (ndc[1][0] - ndc[0][0]) * (ndc[2][1] - ndc[0][1])
        - (ndc[2][0] - ndc[0][0]) * (ndc[1][1] - ndc[0][1]);
    if area.is_nan() || area <= 0.0 {
        return None;
    }

    // Find the Rows of Pixels the Triangle Touches=================================================
    let top = triangle.y.iter().copied().fold(f32::INFINITY, f32::min);
    let bottom = triangle.y.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let left = triangle.x.iter().copied().fold(f32::INFINITY, f32::min);
    let right = triangle.x.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if bottom < 0.0 || top >= height || right < 0.0 || left >= width {
        return None;
    }
    triangle.first_row = top.max(0.0) as usize;
    triangle.last_row = (bottom.min(height - 1.0)).max(0.0) as usize;
    Some(triangle)
}

//==================================================================================================
// Function Name: clip_triangle
//   Description: Cut a triangle by the near plane into up to four corners.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn clip_triangle(corners: [ClipCorner; 3]) -> ([ClipCorner; 4], usize) {
    let mut output = [corners[0]; 4];
    let mut count = 0;
    for slot in 0..3 {
        let (a, b) = (corners[slot], corners[(slot + 1) % 3]);
        let (a_inside, b_inside) = (a.position[2] >= 0.0, b.position[2] >= 0.0);
        if a_inside {
            output[count] = a;
            count += 1;
        }
        if a_inside != b_inside {
            let t = a.position[2] / (a.position[2] - b.position[2]);
            output[count] = ClipCorner {
                position: [0, 1, 2, 3].map(|k| a.position[k] + t * (b.position[k] - a.position[k])),
                light: a.light + t * (b.light - a.light),
                color: [0, 1, 2].map(|k| a.color[k] + t * (b.color[k] - a.color[k])),
            };
            count += 1;
        }
    }
    (output, count)
}

//==================================================================================================
// Function Name: clip_line
//   Description: Cut a line by the near plane or drop it when fully behind it.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn clip_line(start: [f32; 4], end: [f32; 4], color: Option<[u8; 3]>) -> Option<ClipLine> {
    let (a_inside, b_inside) = (start[2] >= 0.0, end[2] >= 0.0);
    if !a_inside && !b_inside {
        return None;
    }
    if a_inside && b_inside {
        return Some(ClipLine { start, end, color });
    }
    let t = start[2] / (start[2] - end[2]);
    let cut = [0, 1, 2, 3].map(|k| start[k] + t * (end[k] - start[k]));
    Some(if a_inside {
        ClipLine {
            start,
            end: cut,
            color,
        }
    } else {
        ClipLine {
            start: cut,
            end,
            color,
        }
    })
}

//==================================================================================================
// Function Name: draw_triangle
//   Description: Draw a triangle into a band of rows with depth and light per pixel.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn draw_triangle(
    triangle: &ScreenTriangle,
    band: (usize, usize),
    buffers: (&mut [u8], &mut [f32]),
) {
    let body = triangle.color;
    let (first_band_row, width) = band;
    let (pixel_rows, depth_rows) = buffers;
    let band_rows = depth_rows.len() / width;
    let [x0, x1, x2] = triangle.x;
    let [y0, y1, y2] = triangle.y;
    let area = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0);
    if area.abs() < 1.0e-12 {
        return;
    }
    let first = triangle.first_row.max(first_band_row);
    let last = triangle.last_row.min(first_band_row + band_rows - 1);
    let left = (x0.min(x1).min(x2).max(0.0)) as usize;
    let right = (x0.max(x1).max(x2).min(width as f32 - 1.0)).max(0.0) as usize;
    for row in first..=last {
        let py = row as f32 + 0.5;
        for column in left..=right {
            let px = column as f32 + 0.5;
            let w0 = ((x1 - px) * (y2 - py) - (x2 - px) * (y1 - py)) / area;
            let w1 = ((x2 - px) * (y0 - py) - (x0 - px) * (y2 - py)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                continue;
            }
            let z = w0 * triangle.depth[0] + w1 * triangle.depth[1] + w2 * triangle.depth[2];
            let local = (row - first_band_row) * width + column;
            if !(0.0..=1.0).contains(&z) || z >= depth_rows[local] {
                continue;
            }
            let inverse = w0 * triangle.inverse_w[0]
                + w1 * triangle.inverse_w[1]
                + w2 * triangle.inverse_w[2];
            let light = (w0 * triangle.light_over_w[0]
                + w1 * triangle.light_over_w[1]
                + w2 * triangle.light_over_w[2])
                / inverse;
            depth_rows[local] = z;
            if let Some(colors) = &triangle.color_over_w {
                // Take the Color of the Corners and Only a Share of the Studio Light===============
                let shade = 1.0 - COLOR_SHADE_SHARE + COLOR_SHADE_SHARE * light;
                for channel in 0..3 {
                    let value = (w0 * colors[0][channel]
                        + w1 * colors[1][channel]
                        + w2 * colors[2][channel])
                        / inverse;
                    pixel_rows[local * 4 + channel] =
                        (value * shade * 255.0).clamp(0.0, 255.0) as u8;
                }
            } else {
                for channel in 0..3 {
                    pixel_rows[local * 4 + channel] =
                        (f32::from(body[channel]) * light).clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

//==================================================================================================
// Function Name: get_screen_lines
//   Description: Take the lines to pixels with a half width and round ends.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_screen_lines(
    lines: &[ClipLine],
    size: (usize, usize),
    width_and_bias: (f32, f32),
) -> Vec<ScreenLine> {
    let (width, height) = (size.0 as f32, size.1 as f32);
    let (half_width, bias) = width_and_bias;
    let to_pixels = |point: [f32; 4]| {
        let inverse = 1.0 / point[3];
        (
            (0.5 + 0.5 * point[0] * inverse) * width,
            (0.5 - 0.5 * point[1] * inverse) * height,
            (point[2] - bias) * inverse,
        )
    };
    lines
        .iter()
        .filter_map(|line| {
            let half_width = if line.color.is_some() {
                half_width * EMPHASIS_WIDTH
            } else {
                half_width
            };
            let (ax, ay, az) = to_pixels(line.start);
            let (bx, by, bz) = to_pixels(line.end);
            let (top, bottom) = (ay.min(by) - half_width - 1.0, ay.max(by) + half_width + 1.0);
            let (left, right) = (ax.min(bx) - half_width - 1.0, ax.max(bx) + half_width + 1.0);
            if bottom < 0.0 || top >= height || right < 0.0 || left >= width {
                return None;
            }
            Some(ScreenLine {
                color: line.color,
                start: (ax, ay, az),
                end: (bx, by, bz),
                half_width,
                first_row: top.max(0.0) as usize,
                last_row: bottom.min(height - 1.0).max(0.0) as usize,
                first_column: left.max(0.0) as usize,
                last_column: right.min(width - 1.0).max(0.0) as usize,
            })
        })
        .collect()
}

//==================================================================================================
// Function Name: draw_line
//   Description: Draw a line of its width with round ends into a band of rows.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn draw_line(
    line: &ScreenLine,
    band: (usize, usize),
    color: [u8; 3],
    buffers: (&mut [u8], &[f32]),
) {
    let (first_band_row, width) = band;
    let (pixel_rows, depth_rows) = buffers;
    let band_rows = depth_rows.len() / width;
    let ((ax, ay, az), (bx, by, bz)) = (line.start, line.end);
    let (dx, dy) = (bx - ax, by - ay);
    let length_squared = (dx * dx + dy * dy).max(1.0e-12);
    let half_squared = line.half_width * line.half_width;
    let first = line.first_row.max(first_band_row);
    let last = line.last_row.min(first_band_row + band_rows - 1);
    for row in first..=last {
        for column in line.first_column..=line.last_column {
            let (px, py) = (column as f32 + 0.5, row as f32 + 0.5);
            let t = (((px - ax) * dx + (py - ay) * dy) / length_squared).clamp(0.0, 1.0);
            let (cx, cy) = (ax + t * dx - px, ay + t * dy - py);
            if cx * cx + cy * cy > half_squared {
                continue;
            }
            let local = (row - first_band_row) * width + column;
            if az + t * (bz - az) > depth_rows[local] {
                continue;
            }
            pixel_rows[local * 4..local * 4 + 3].copy_from_slice(&line.color.unwrap_or(color));
        }
    }
}
