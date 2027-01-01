//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Standard Library======================================================
use std::f64::consts::TAU;
use std::sync::Arc;

// Import Components from the Iced Library==========================================================
use iced::widget::{container, stack};
use iced::{Alignment, Element, Length, Padding, Theme};

// Import the Controls over the Model===============================================================
use gudget::overlay::{OVERLAY_GAP, get_overlay};
use gudget::pill::{get_corner_menu, get_segmented_pill};

// Import the Colorbar and the Color Maps===========================================================
use gudget::plot::chart::ChartStyle;
use gudget::plot::colorbar::{Colorbar, get_center_shift};
use gudget::plot::colormap::ColorMap;

// Import the 3D Model==============================================================================
use gudget::model::highlight::{Highlights, Solids};
use gudget::model::mesh::{Mesh3D, SilhouetteEdge, get_empty_mesh, push_triangle, set_bounds};
use gudget::model::model_view::{ModelDisplay, ModelView, ViewParts};
use gudget::model::render_backend::RenderBackend;
use gudget::model::triangle_mesh::get_triangle_mesh;
use gudget::model::viewport::ViewportEvent;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Points of One Tooth as Its Share of the Pitch and Whether They Lie on the Tip=========
const TOOTH: [(f64, bool); 8] = [
    (0.0, false),
    (0.1, false),
    (0.2, false),
    (0.34, true),
    (0.5, true),
    (0.66, true),
    (0.8, false),
    (0.9, false),
];

// Define the Points of a Tooth Where the Outline Has a Corner======================================
const TOOTH_CORNERS: [usize; 4] = [2, 3, 5, 6];

// Define the Radius of the Bore as a Share of the Outer Radius=====================================
const BORE_SHARE: f64 = 0.375;

// Define the Smallest Distance between the Bore and the Teeth as a Share of the Bore===============
const RIM_SHARE: f64 = 0.1;

// Define the Numbers of the Faces of the Gear Where the Teeth Come Last============================
pub const BORE_FACE: u32 = 0;
pub const TOP_FACE: u32 = 1;
pub const BOTTOM_FACE: u32 = 2;
pub const TOOTH_FACE: u32 = 3;

// Define the Colors of a Picked Face the Face under the Mouse and the Arrow========================
pub const PICKED_COLOR: [u8; 3] = [255, 150, 40];
const HOVER_COLOR: [u8; 3] = [90, 190, 210];
const ARROW_COLOR: [u8; 3] = [220, 70, 80];

// Define the Number of Steps along Each Side of the Wave===========================================
const WAVE_STEPS: usize = 120;

// Define the Side of the Image Drawn on the Processor and the Line Thickness=======================
const RESOLUTION: u32 = 1200;
const LINE_THICKNESS: i32 = 1;

// Define the Side of the View in the Window at Its First Size======================================
const VIEW_SIDE: u32 = 700;

// Define the Lowest and the Highest Value of the Colorbar==========================================
const HEIGHT_RANGE: (f64, f64) = (-0.25, 1.0);

// Define the Room above and below the Colorbar Left for the Controls===============================
const COLORBAR_ROOM: f32 = 72.0;

//==================================================================================================
// Options
//==================================================================================================
// Declare the Models of the Example================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelKind {
    // Define the Model of a Gear===================================================================
    Gear,

    // Define the Model of a Wave===================================================================
    Wave,
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum ModelMessage {
    // Define the Message for the Chosen Model======================================================
    KindSelected(ModelKind),

    // Define the Message for the Color Map=========================================================
    ColorMapSelected(ColorMap),

    // Define the Message for the Mouse over the View===============================================
    ViewportChanged(ViewportEvent),

    // Define the Message for the Fit Button========================================================
    FitPressed,
}

//==================================================================================================
// State
//==================================================================================================
// Declare the Measures of a Gear in Meters with the Depth of Its Teeth as a Share of the Radius====
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GearShape {
    // Define the Number of Teeth===================================================================
    pub num_tooth: u32,

    // Define the Radius of the Pitch Circle========================================================
    pub radius: f64,

    // Define the Depth of the Teeth================================================================
    pub depth: f64,

    // Define the Width of the Gear=================================================================
    pub width: f64,
}

impl Default for GearShape {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            num_tooth: 18,
            radius: 0.048,
            depth: 1.0 / 6.0,
            width: 0.016,
        }
    }
}

// Declare the Page of the 3D Models================================================================
pub struct ModelPage {
    // Define the Model Shown and the Color Map of the Wave=========================================
    pub kind: ModelKind,

    // Define the Chosen Color Map==================================================================
    pub color_map: ColorMap,

    // Define Whether the Graphics Card or the Processor Draws the Model============================
    pub backend: RenderBackend,

    // Define the Meshes of the Two Models and the Arrow on the Axis of the Gear====================
    gear: Arc<Mesh3D>,

    // Define the Wave with the Color Map It Is Drawn In============================================
    wave: Option<(ColorMap, Arc<Mesh3D>)>,

    // Define the Arrow beside the Gear=============================================================
    arrow: Arc<Solids>,

    // Define the Faces Picked with the Mouse and the Face under It=================================
    pub picked: Vec<u32>,

    // Define the Face under the Mouse==============================================================
    pub hover: Option<u32>,

    // Define the View Turned with the Mouse========================================================
    view: ModelView,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Default for ModelPage {
    //==============================================================================================
    // Function Name: default
    //   Description: Show the gear before the graphics of the window are known.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn default() -> Self {
        Self {
            kind: ModelKind::Gear,
            color_map: ColorMap::Viridis,
            backend: RenderBackend::Cpu,
            gear: Arc::new(get_gear(GearShape::default())),
            wave: None,
            arrow: Arc::new(get_arrow()),
            picked: Vec::new(),
            hover: None,
            view: ModelView::default(),
        }
    }
}

impl ModelPage {
    //==============================================================================================
    // Function Name: update
    //   Description: Define how the page responds to the mouse and its controls.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub fn update(&mut self, message: ModelMessage) {
        match message {
            ModelMessage::KindSelected(kind) => self.kind = kind,
            ModelMessage::ColorMapSelected(color_map) => self.color_map = color_map,
            ModelMessage::ViewportChanged(ViewportEvent::Hovered {
                x,
                y,
                aspect,
                height,
            }) => self.hover = self.view.pick_face((x, y), (aspect, height)),
            ModelMessage::ViewportChanged(ViewportEvent::Clicked {
                x,
                y,
                aspect,
                height,
            }) => {
                if let Some(face) = self.view.pick_face((x, y), (aspect, height)) {
                    let count = self.picked.len();
                    self.picked.retain(|&other| other != face);
                    if self.picked.len() == count {
                        self.picked.push(face);
                    }
                }
            }
            ModelMessage::ViewportChanged(event) => self.view.update(event),
            ModelMessage::FitPressed => self.view.fit(),
        }
    }

    //==============================================================================================
    // Function Name: sync
    //   Description: Bring the model on the screen up to date in the colors of a theme.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub fn sync(&mut self, theme: &Theme) {
        let display = get_display(theme, self.backend);
        match self.kind {
            ModelKind::Gear => {
                let picked = self.picked.iter().map(|&face| (face, PICKED_COLOR));
                self.view.set_highlights(Highlights {
                    faces: picked
                        .chain(self.hover.map(|face| (face, HOVER_COLOR)))
                        .collect(),
                    edges: Vec::new(),
                    solids: Arc::clone(&self.arrow),
                });
                self.view.set_view_shift(0.0);
                self.view.show(0, &self.gear, display);
            }
            ModelKind::Wave => {
                let color_map = self.color_map;
                if self
                    .wave
                    .as_ref()
                    .is_none_or(|(drawn, _)| *drawn != color_map)
                {
                    self.wave = Some((color_map, Arc::new(get_wave(color_map))));
                }
                self.view.set_highlights(Highlights::default());
                self.view
                    .set_view_shift(get_center_shift(VIEW_SIDE, 1.0, OVERLAY_GAP));
                if let Some((_, wave)) = &self.wave {
                    self.view.show(1, wave, display);
                }
            }
        }
    }

    //==============================================================================================
    // Function Name: view
    //   Description: Show the model with its controls and the colorbar of the wave.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub fn view(&self) -> Element<'_, ModelMessage> {
        let is_gear = self.kind == ModelKind::Gear;
        let title = if is_gear {
            "Gear: Click a Face to Color It"
        } else {
            "Wave Height"
        };
        let model = self.view.get_view(
            ModelMessage::ViewportChanged,
            ViewParts {
                title: String::from(title),
                on_fit: Some(ModelMessage::FitPressed),
                has_help: true,
                has_axes: true,
                pick: is_gear,
                left: None,
            },
        );
        let switch = get_overlay(
            get_segmented_pill(
                &[
                    (ModelKind::Gear, String::from("Gear")),
                    (ModelKind::Wave, String::from("Wave")),
                ],
                self.kind,
                ModelMessage::KindSelected,
            ),
            Alignment::End,
            Alignment::Start,
        );

        // Put the Colorbar on the Right Edge between the Switch and the Fit Button=================
        let colorbar = (!is_gear).then(|| {
            container(Colorbar::new(HEIGHT_RANGE, 0.0, self.color_map, "Height [mm]", 1.0).view())
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::End)
                .padding(Padding {
                    top: COLORBAR_ROOM,
                    right: OVERLAY_GAP,
                    bottom: COLORBAR_ROOM,
                    left: 0.0,
                })
        });
        let menu = (!is_gear).then(|| {
            get_overlay(
                get_corner_menu(
                    &ColorMap::ALL[..],
                    self.color_map,
                    ModelMessage::ColorMapSelected,
                ),
                Alignment::Start,
                Alignment::Start,
            )
            .padding(Padding::from(OVERLAY_GAP).left(4.0 * OVERLAY_GAP))
        });
        stack![model].push(colorbar).push(menu).push(switch).into()
    }
}

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_display
//   Description: Get how a model is drawn on the background of the plots.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_display(theme: &Theme, backend: RenderBackend) -> ModelDisplay {
    let background = ChartStyle::new(theme, "", RESOLUTION).background_color;
    ModelDisplay {
        backend,
        background: [background.0, background.1, background.2],
        line_thickness: LINE_THICKNESS,
        resolution: RESOLUTION,
        scale_factor: 1.0,
    }
}

//==================================================================================================
// Function Name: push_corner
//   Description: Add a corner point with its unit normal to a mesh.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn push_corner(mesh: &mut Mesh3D, position: [f64; 3], normal: [f64; 3]) -> u32 {
    mesh.positions.push(position.map(|value| value as f32));
    mesh.normals.push(normal.map(|value| value as f32));
    (mesh.positions.len() - 1) as u32
}

//==================================================================================================
// Function Name: push_quad
//   Description: Add a face piece of four corners in order around it with a normal at each.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn push_quad(mesh: &mut Mesh3D, corners: [([f64; 3], [f64; 3]); 4], face: u32) -> [u32; 4] {
    let indices = corners.map(|(position, normal)| push_corner(mesh, position, normal));
    let [a, b, c, d] = indices;
    push_triangle(mesh, [a, b, c], face);
    push_triangle(mesh, [a, c, d], face);
    indices
}

//==================================================================================================
// Function Name: get_gear
//   Description: Make a gear whose bore two sides and teeth are faces of their own.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_gear(shape: GearShape) -> Mesh3D {
    let mut mesh = get_empty_mesh();
    let num_tooth = shape.num_tooth.max(1) as usize;
    let count = num_tooth * TOOTH.len();
    let bore = shape.radius * BORE_SHARE;
    let half_width = shape.width / 2.0;

    // Keep the Lowest Place between Two Teeth outside the Bore=====================================
    let root = (shape.radius * (1.0 - shape.depth)).max(bore * (1.0 + RIM_SHARE));
    let at = |index: usize| {
        let (tooth, slot) = (index / TOOTH.len() % num_tooth, index % TOOTH.len());
        let (share, is_tip) = TOOTH[slot];
        let (sin, cos) = (TAU * (tooth as f64 + share) / num_tooth as f64).sin_cos();
        ([cos, sin], if is_tip { shape.radius } else { root })
    };
    let place = |direction: [f64; 2], radius: f64, z: f64| {
        [radius * direction[0], radius * direction[1], z]
    };
    for index in 0..count {
        let ((first, r_first), (second, r_second)) = (at(index), at(index + 1));
        let ends = [half_width, -half_width];

        // Join the Bore and the Outline on Both Sides==============================================
        for (z, face) in ends.into_iter().zip([TOP_FACE, BOTTOM_FACE]) {
            let normal = [0.0, 0.0, z.signum()];
            let corners = [
                place(first, bore, z),
                place(first, r_first, z),
                place(second, r_second, z),
                place(second, bore, z),
            ];
            let [a, b, c, d] = push_quad(&mut mesh, corners.map(|p| (p, normal)), face);
            mesh.edges.extend([[b, c], [a, d]]);
            mesh.edge_ids.extend([face, face]);
        }

        // Close the Outline with a Flat Piece Whose Normal Points Away from the Axis===============
        let (p, q) = (place(first, r_first, 0.0), place(second, r_second, 0.0));
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let normal = [dy / dx.hypot(dy), -dx / dx.hypot(dy), 0.0];
        let corners = [
            place(first, r_first, half_width),
            place(first, r_first, -half_width),
            place(second, r_second, -half_width),
            place(second, r_second, half_width),
        ];
        let face = TOOTH_FACE + (index / TOOTH.len()) as u32;
        let [a, b, ..] = push_quad(&mut mesh, corners.map(|p| (p, normal)), face);
        if root < shape.radius && TOOTH_CORNERS.contains(&(index % TOOTH.len())) {
            mesh.edges.push([a, b]);
            mesh.edge_ids.push(face);
        }

        // Close the Bore with a Smooth Piece Whose Normals Point to the Axis=======================
        let inward = |direction: [f64; 2]| [-direction[0], -direction[1], 0.0];
        let corners = [(first, 0), (first, 1), (second, 1), (second, 0)]
            .map(|(direction, end)| (place(direction, bore, ends[end]), inward(direction)));
        push_quad(&mut mesh, corners, BORE_FACE);
    }
    set_bounds(&mut mesh);
    mesh
}

//==================================================================================================
// Function Name: get_arrow
//   Description: Make an arrow on the axis of the gear from loose triangles.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_arrow() -> Solids {
    let (low, base, tip) = (0.008, 0.030, 0.042);
    let (shaft, head) = (0.0015, 0.004);
    let steps = 24;
    let at = |index: usize, radius: f64, z: f64| {
        let (sin, cos) = (TAU * index as f64 / steps as f64).sin_cos();
        [radius * cos, radius * sin, z]
    };
    let mut triangles = Vec::new();
    for index in 0..steps {
        let next = index + 1;
        let (a, b) = (at(index, shaft, low), at(next, shaft, low));
        let (c, d) = (at(next, shaft, base), at(index, shaft, base));
        let (e, f) = (at(index, head, base), at(next, head, base));
        triangles.extend([[a, b, c], [a, c, d], [b, a, [0.0, 0.0, low]]]);
        triangles.extend([[e, f, [0.0, 0.0, tip]], [f, e, [0.0, 0.0, base]]]);
    }
    let mesh = get_triangle_mesh(&triangles);
    Solids {
        colors: vec![ARROW_COLOR; mesh.triangles.len()],
        positions: mesh.positions,
        normals: mesh.normals,
        triangles: mesh.triangles,
    }
}

//==================================================================================================
// Function Name: get_wave
//   Description: Make a wave seen from both sides and colored by its height.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_wave(color_map: ColorMap) -> Mesh3D {
    let mut mesh = get_empty_mesh();
    let count = WAVE_STEPS + 1;
    let height = |x: f64, y: f64| {
        let radius = 3.5 * x.hypot(y) * TAU / 2.0;
        if radius < 1.0e-9 {
            1.0
        } else {
            radius.sin() / radius
        }
    };
    let slope = |x: f64, y: f64| {
        let step = 1.0e-4;
        let along =
            |dx: f64, dy: f64| (height(x + dx, y + dy) - height(x - dx, y - dy)) / (2.0 * step);
        [along(step, 0.0), along(0.0, step)]
    };

    // Place the Corners of the Upper Side and Then the Same Corners of the Lower Side==============
    for side in [1.0, -1.0] {
        for (row, column) in (0..count).flat_map(|row| (0..count).map(move |c| (row, c))) {
            let [x, y] = [column, row].map(|k| 2.0 * k as f64 / WAVE_STEPS as f64 - 1.0);
            let ([a, b], z) = (slope(x, y), height(x, y));
            let length = (1.0 + 0.25 * (a * a + b * b)).sqrt();
            let normal = [-0.5 * a, -0.5 * b, 1.0].map(|value| side * value / length);
            push_corner(&mut mesh, [x, y, 0.5 * z], normal);
            let color = color_map.get_rgb((z - HEIGHT_RANGE.0) / (HEIGHT_RANGE.1 - HEIGHT_RANGE.0));
            mesh.colors
                .push(color.map(|channel| f32::from(channel) / 255.0));
        }
    }
    let at = |side: usize, row: usize, column: usize| {
        (side * count * count + row * count + column) as u32
    };
    for side in 0..2 {
        for (row, column) in (0..WAVE_STEPS).flat_map(|row| (0..WAVE_STEPS).map(move |c| (row, c)))
        {
            let [a, b] = [0, 1].map(|k| at(side, row, column + k));
            let [d, c] = [0, 1].map(|k| at(side, row + 1, column + k));
            push_triangle(&mut mesh, [a, b, c], side as u32);
            push_triangle(&mut mesh, [a, c, d], side as u32);

            // Outline the Surface Where It Turns Away from the Eye=================================
            if side == 0 && row > 0 {
                let normals = [row - 1, row + 1].map(|k| mesh.normals[at(0, k, column) as usize]);
                mesh.silhouettes.push(SilhouetteEdge {
                    ends: [a, b],
                    normals,
                });
            }
        }
    }

    // Draw the Border of the Wave==================================================================
    for k in 0..WAVE_STEPS {
        mesh.edges.extend([
            [at(0, 0, k), at(0, 0, k + 1)],
            [at(0, WAVE_STEPS, k), at(0, WAVE_STEPS, k + 1)],
            [at(0, k, 0), at(0, k + 1, 0)],
            [at(0, k, WAVE_STEPS), at(0, k + 1, WAVE_STEPS)],
        ]);
    }
    mesh.edge_ids = vec![0; mesh.edges.len()];
    set_bounds(&mut mesh);
    mesh
}
