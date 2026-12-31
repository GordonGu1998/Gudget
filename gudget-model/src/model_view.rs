//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Standard Library======================================================
use std::sync::Arc;

// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;
use iced::widget::{Shader, canvas, container, row, stack, text};
use iced::{Alignment, Element, Length, Padding};

// Import the Controls over the Model from the Gudget Library=======================================
use gudget::Icon;
use gudget::fonts;
use gudget::help::get_info_icon;
use gudget::overlay::{OVERLAY_GAP, get_overlay};
use gudget::pill::get_pill_icon_button;

// Import the Plots from the Gudget Plot Library====================================================
use gudget_plot::allocated_image::AllocatedImage;
use gudget_plot::backend::EM_RATIO;
use gudget_plot::chart::{CHART_MARGIN, CHART_TITLE_SIZE, empty_handle};

// Import the Model and the Camera==================================================================
use crate::camera::{Camera, get_fitted_camera, orbit, pan, zoom};
use crate::highlight::{Highlights, ModelColors};
use crate::mesh::{Mesh3D, get_empty_mesh};
use crate::pick::{pick_edge, pick_face, pick_point};

// Import the Two Renderers and the Layer over the Model============================================
use crate::model_gpu::ModelScene;
use crate::rasterizer::get_model_image;
use crate::render_backend::RenderBackend;
use crate::viewport::{Viewport3D, ViewportEvent};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Model Body Color Lighter on Dark and Deeper on Light Backgrounds======================
const BODY_COLOR_DARK_THEME: [u8; 3] = [190, 198, 212];
const BODY_COLOR_LIGHT_THEME: [u8; 3] = [140, 152, 172];
const EDGE_SHADE: f32 = 0.28;

// Define the Width of the Lines in Pixels per Unit of the Line Thickness of the Settings===========
const LINE_WIDTH_PER_THICKNESS: f32 = 1.2;

// Define the Share of the Plot Side Drawn While the Mouse Drags the Model==========================
const DRAG_RESOLUTION_SHARE: f32 = 0.5;

// Define the Longest Side of an Image Drawn on the Processor in Pixels=============================
const MAX_SIDE: usize = 8192;

// Define the Smallest Share of the Plot Width a Shifted View Leaves to the Model===================
const MIN_FREE_SHARE: f64 = 0.25;

//==================================================================================================
// State
//==================================================================================================
// Declare What the Image of the Model Was Last Drawn with to Draw It Again Only When It Differs====
#[derive(Debug, Clone, PartialEq)]
struct ModelKey {
    // Define the Version of the Model==============================================================
    mesh_version: u64,

    // Define the Camera That Looks at It===========================================================
    camera: Camera,

    // Define the Side Length of the Picture in Pixels==============================================
    side: usize,

    // Define Whether the Picture Is Drawn Larger First=============================================
    supersample: bool,

    // Define the Colors of the Model===============================================================
    colors: ModelColors,

    // Define the Width of the Lines================================================================
    line_thickness: i32,

    // Define the Faces Edges and Solids in Other Colors============================================
    highlights: Highlights,
}

// Declare the Optional Parts over a Model Which Are All Left Out by Default========================
/// The parts shown over a model. All are left out by default.
pub struct ViewParts<'a, Message> {
    // Define the Title Which Is Left Out When It Is Empty==========================================
    /// The title, left out when it is empty.
    pub title: String,

    // Define the Message of the Fit Button=========================================================
    /// The message of the Fit button, which is left out without one.
    pub on_fit: Option<Message>,

    // Define Whether the Icon Explaining the Mouse and the Triad of the Axes Are Shown=============
    /// Whether an icon explains what the mouse does.
    pub has_help: bool,

    // Define Whether the Axes Are Shown in the Corner==============================================
    /// Whether the X, Y and Z axes are shown in the lower left corner.
    pub has_axes: bool,

    // Define Whether the Mouse Reports the Places It Points at and Clicks==========================
    /// Whether the mouse reports where it points and clicks.
    pub pick: bool,

    // Define the Controls of the Caller in the Upper Left Corner===================================
    /// A control of your own in the upper left corner.
    pub left: Option<Element<'a, Message>>,
}

// Declare How a Program Wants Its Model Drawn======================================================
/// How a model is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelDisplay {
    // Define Whether the Graphics Card or the Processor Draws the Model============================
    /// Whether the graphics card or the processor draws the model.
    pub backend: RenderBackend,

    // Define the Background Color the Line Thickness and the Side of the Plot in Pixels============
    /// The color behind the model, as red, green and blue.
    pub background: [u8; 3],

    // Define the Thickness of the Lines============================================================
    /// Thickness of the lines, where 1 is thin.
    pub line_thickness: i32,

    // Define the Side of the View in Pixels========================================================
    /// Side of the view in pixels.
    pub resolution: u32,

    // Define the Scale Factor of the Window to Draw the Title as the Plots Do======================
    /// The scale factor of the window.
    pub scale_factor: f32,
}

// Declare the View of a Model Turned and Zoomed with the Mouse=====================================
/// The view of a model, which turns, moves and zooms with the mouse.
///
/// Keep it in the state of the program, give it a model with [`show`](Self::show), pass every event
/// to [`update`](Self::update) and place it with [`get_view`](Self::get_view).
#[derive(Debug, Clone)]
pub struct ModelView {
    // Define the Model with the Number of the Object It Shows and the Camera Looking at It=========
    mesh: Arc<Mesh3D>,

    // Define the Number of the Model in View=======================================================
    object: Option<u32>,

    // Define the Camera That Looks at It===========================================================
    camera: Camera,

    // Define Whether the Mouse Is Dragging the Model Which Makes the Frames Smaller and Faster=====
    interacting: bool,

    // Define How the Model Is Drawn and with What Colors and Line Thickness========================
    backend: RenderBackend,

    // Define the Colors of the Model===============================================================
    colors: ModelColors,

    // Define the Width of the Lines================================================================
    line_thickness: i32,

    // Define the Pixels of the Screen per Point====================================================
    scale_factor: f32,

    // Define the Faces and Edges Drawn in a Color of Their Own and the Solids beside the Model=====
    highlights: Highlights,

    // Define the Shift of the View Center Which Leaves Room for a Layer over the Model=============
    view_shift: f64,

    // Define the Model Image on the Processor and Its Drawing Key==================================
    model_handle: Handle,

    // Define the Values of the Picture Drawn Last==================================================
    model_key: Option<ModelKey>,

    // Define the Empty Picture before the First One================================================
    placeholder: Handle,
}

//==================================================================================================
// Function Name: get_model_colors
//   Description: Choose the colors of the model for a background.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_model_colors(background: [u8; 3]) -> ModelColors {
    let luma = 0.299 * f32::from(background[0])
        + 0.587 * f32::from(background[1])
        + 0.114 * f32::from(background[2]);
    let body = if luma < 128.0 {
        BODY_COLOR_DARK_THEME
    } else {
        BODY_COLOR_LIGHT_THEME
    };
    ModelColors {
        background,
        body,
        line: body.map(|channel| (f32::from(channel) * EDGE_SHADE) as u8),
    }
}

//==================================================================================================
// Implementation
//==================================================================================================
impl<Message> Default for ViewParts<'_, Message> {
    //==============================================================================================
    // Function Name: default
    //   Description: Show the model alone.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn default() -> Self {
        Self {
            title: String::new(),
            on_fit: None,
            has_help: false,
            has_axes: false,
            pick: false,
            left: None,
        }
    }
}

impl Default for ModelView {
    //==============================================================================================
    // Function Name: default
    //   Description: Create a view with no model.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn default() -> Self {
        Self {
            mesh: Arc::new(get_empty_mesh()),
            object: None,
            camera: get_fitted_camera(([0.0; 3], [1.0; 3])),
            interacting: false,
            backend: RenderBackend::Cpu,
            colors: get_model_colors([0; 3]),
            line_thickness: 1,
            scale_factor: 1.0,
            highlights: Highlights::default(),
            view_shift: 0.0,
            model_handle: empty_handle(),
            model_key: None,
            placeholder: empty_handle(),
        }
    }
}

impl ModelView {
    //==============================================================================================
    // Function Name: fit
    //   Description: Put the camera on the default view of the model.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// Shows the whole model again.
    pub fn fit(&mut self) {
        self.camera = self.get_fitted(self.mesh.bounds);
    }

    //==============================================================================================
    // Function Name: get_fitted
    //   Description: Fit the camera to a box with the view center shifted and the model smaller.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_fitted(&self, bounds: ([f32; 3], [f32; 3])) -> Camera {
        let mut camera = get_fitted_camera(bounds);
        camera.shift = self.view_shift;
        camera.distance /= (1.0 + self.view_shift).max(MIN_FREE_SHARE);
        camera
    }

    //==============================================================================================
    // Function Name: set_view_shift
    //   Description: Shift the view center so the model is centered beside a layer over it.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// Moves the center of the view, so the model stays centered beside a colorbar.
    ///
    /// The value comes from `get_center_shift` of `gudget-plot`.
    pub fn set_view_shift(&mut self, shift: f64) {
        self.view_shift = shift;
        self.camera.shift = shift;
    }

    //==============================================================================================
    // Function Name: set_highlights
    //   Description: Set the faces and edges drawn in a color of their own.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// Sets the faces, the lines and the solids that stand out.
    pub fn set_highlights(&mut self, highlights: Highlights) {
        self.highlights = highlights;
    }

    //==============================================================================================
    // Function Name: pick_face
    //   Description: Find the face of the model under a point of the view.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The number of the face at a point.
    ///
    /// `point` runs from -1 to 1 across the view and up. `viewport` is the width of the view
    /// divided by its height, and its height in pixels.
    pub fn pick_face(&self, point: (f64, f64), viewport: (f64, f64)) -> Option<u32> {
        pick_face(&self.mesh, &self.camera, point, viewport)
    }

    //==============================================================================================
    // Function Name: pick_edge
    //   Description: Find the visible line of the model near a point of the view.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The number of the visible line near a point.
    ///
    /// It takes the same arguments as [`pick_face`](Self::pick_face).
    pub fn pick_edge(&self, point: (f64, f64), viewport: (f64, f64)) -> Option<u32> {
        pick_edge(&self.mesh, &self.camera, point, viewport)
    }

    //==============================================================================================
    // Function Name: pick_point
    //   Description: Find the face and the position on it under a point of the view.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The number of the face at a point and the position on it, in meters.
    ///
    /// It takes the same arguments as [`pick_face`](Self::pick_face).
    pub fn pick_point(&self, point: (f64, f64), viewport: (f64, f64)) -> Option<(u32, [f64; 3])> {
        pick_point(&self.mesh, &self.camera, point, viewport)
    }

    //==============================================================================================
    // Update Logic
    //==============================================================================================
    //==============================================================================================
    // Function Name: update
    //   Description: Orbit pan or zoom the camera by what the mouse did over the model.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// Turns, moves or zooms the camera for an event of the mouse.
    ///
    /// Call [`show`](Self::show) afterwards, so the processor draws the new picture too.
    pub fn update(&mut self, event: ViewportEvent) {
        match event {
            ViewportEvent::Dragged {
                dx,
                dy,
                pan: true,
                height,
            } => {
                pan(&mut self.camera, dx, dy, height);
                self.interacting = true;
            }
            ViewportEvent::Dragged {
                dx, dy, pan: false, ..
            } => {
                orbit(&mut self.camera, dx, dy);
                self.interacting = true;
            }
            ViewportEvent::DragEnded => self.interacting = false,
            ViewportEvent::Hovered { .. } | ViewportEvent::Clicked { .. } => {}
            ViewportEvent::Zoomed {
                steps,
                x,
                y,
                aspect,
            } => zoom(&mut self.camera, steps, (x - self.view_shift, y), aspect),
        }
    }

    //==============================================================================================
    // Function Name: show
    //   Description: Bring the view up to date with the model of an object and the display.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// Shows a model and draws it again when something changed.
    ///
    /// A new `object` number shows the whole model. The same number keeps the view, so a model can
    /// change while the user looks at it.
    pub fn show(&mut self, object: u32, mesh: &Arc<Mesh3D>, display: ModelDisplay) {
        self.backend = display.backend;
        self.line_thickness = display.line_thickness;
        self.scale_factor = display.scale_factor;
        self.colors = get_model_colors(display.background);

        // Fit the Camera to a New Object and Keep the View of the Same Object When It Changes======
        if !Arc::ptr_eq(&self.mesh, mesh) {
            if !mesh.positions.is_empty() {
                let fitted = self.get_fitted(mesh.bounds);
                if self.object != Some(object) || self.mesh.positions.is_empty() {
                    self.camera = fitted;
                } else {
                    self.camera.center = fitted.center;
                    self.camera.radius = fitted.radius;
                }
            }
            self.mesh = Arc::clone(mesh);
            self.object = Some(object);
        }
        self.draw(display.resolution);
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the image of the model on the processor.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw(&mut self, resolution: u32) {
        if self.backend != RenderBackend::Cpu {
            return;
        }
        let (share, supersample) = if self.interacting {
            (DRAG_RESOLUTION_SHARE, false)
        } else {
            (1.0, true)
        };
        let side = ((resolution as f32 * share) as usize).clamp(1, MAX_SIDE);
        let key = ModelKey {
            mesh_version: self.mesh.version,
            camera: self.camera,
            side,
            supersample,
            colors: self.colors,
            line_thickness: self.line_thickness,
            highlights: self.highlights.clone(),
        };
        if self.model_key.as_ref() != Some(&key) {
            let line_width = self.line_thickness as f32 * LINE_WIDTH_PER_THICKNESS * side as f32
                / resolution.max(1) as f32;
            let pixels = get_model_image(
                &self.mesh,
                &self.camera,
                self.colors,
                line_width,
                (side, side),
                supersample,
                &self.highlights,
            );
            self.model_handle = Handle::from_rgba(side as u32, side as u32, pixels);
            self.model_key = Some(key);
        }
    }

    //==============================================================================================
    // Function Name: get_view
    //   Description: Build the model with the layer over it and the parts the caller wants.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The model with the parts over it.
    ///
    /// `on_event` makes the message for every event of the mouse.
    pub fn get_view<'a, Message: Clone + 'a>(
        &'a self,
        on_event: fn(ViewportEvent) -> Message,
        parts: ViewParts<'a, Message>,
    ) -> Element<'a, Message> {
        let ViewParts {
            title,
            on_fit,
            has_help,
            has_axes,
            pick,
            left,
        } = parts;
        let has_fit = on_fit.is_some();
        let model: Element<'a, Message> = match self.backend {
            RenderBackend::Cpu => AllocatedImage::new(self.model_handle.clone())
                .square()
                .into(),
            RenderBackend::Gpu => stack![
                AllocatedImage::new(self.placeholder.clone()).square(),
                Shader::new(ModelScene {
                    mesh: Arc::clone(&self.mesh),
                    camera: self.camera,
                    colors: self.colors,
                    line_width: self.line_thickness as f32 * LINE_WIDTH_PER_THICKNESS,
                    highlights: self.highlights.clone(),
                })
                .width(Length::Fill)
                .height(Length::Fill)
            ]
            .into(),
        };
        let layer = canvas(Viewport3D {
            camera: &self.camera,
            on_event,
            pick,
            has_axes,
        })
        .width(Length::Fill)
        .height(Length::Fill);

        // Draw the Title at the Same Place as the Plots============================================
        let scale = self.scale_factor.max(0.5);
        let title = (!title.is_empty()).then(|| {
            container(
                text(title)
                    .size((CHART_TITLE_SIZE / EM_RATIO) as f32 / scale)
                    .font(fonts::BOLD),
            )
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .padding(Padding::default().top(CHART_MARGIN as f32 / scale))
        });

        // Put the Fit Button in the Lower Right Corner=============================================
        let fit = on_fit.map(|on_fit| {
            get_overlay(
                get_pill_icon_button(Icon::Maximize, "Fit the model to the view.", on_fit),
                Alignment::End,
                Alignment::End,
            )
        });

        // Put the Controls of the Caller beside the Help Icon in the Upper Left Corner=============
        let help = has_help.then(|| get_view_help(has_fit));
        let corner = (has_help || left.is_some()).then(|| {
            get_overlay(
                row![]
                    .push(help)
                    .push(left)
                    .spacing(OVERLAY_GAP)
                    .align_y(Alignment::Center),
                Alignment::Start,
                Alignment::Start,
            )
        });
        stack![model, layer]
            .push(title)
            .push(fit)
            .push(corner)
            .into()
    }
}

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_view_help
//   Description: Generate the icon that explains what the mouse does over a model.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_view_help<'a, Message: 'a>(has_fit: bool) -> Element<'a, Message> {
    let mut lines = vec![
        String::from("Rotate: drag with the left mouse button."),
        String::from(
            "Pan: drag with the right or the middle button, or hold Shift and drag with the left \
             one.",
        ),
        String::from("Zoom: turn the wheel, or scroll with two fingers on a trackpad."),
    ];
    if has_fit {
        lines.push(String::from(
            "Fit: press the button in the lower right corner.",
        ));
    }
    get_info_icon("View Controls", lines)
}
