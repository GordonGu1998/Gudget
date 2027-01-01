//==================================================================================================
// Import
//==================================================================================================
// Import the Shared Pointer to a Mesh==============================================================
use std::sync::Arc;

// Import Components from the Iced Library==========================================================
use iced::{Element, Theme};

// Import the 3D View===============================================================================
use gudget::model::highlight::Highlights;
use gudget::model::mesh::Mesh3D;
use gudget::model::model_view::{ModelDisplay, ModelView, ViewParts};
use gudget::model::render_backend::RenderBackend;
use gudget::model::viewport::ViewportEvent;

// Import the Colors of the Theme and the Gear======================================================
use crate::model::{GearShape, get_gear};
use gudget::plot::chart::ChartStyle;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Side of a Picture Drawn on the Processor in Pixels====================================
const RESOLUTION: u32 = 1200;

// Define the Color of a Picked Face================================================================
const PICKED_COLOR: [u8; 3] = [255, 150, 40];

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Model of the Gear=================================================================
    pub gear: Arc<Mesh3D>,

    // Define the Face under the Mouse==============================================================
    pub picked: Option<u32>,

    // Define the View of the Gear==================================================================
    pub view: ModelView,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            gear: Arc::new(get_gear(GearShape::default())),
            picked: None,
            view: ModelView::default(),
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Mouse over the View===============================================
    ViewportChanged(ViewportEvent),

    // Define the Message for the Fit Button========================================================
    FitPressed,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            // Color the Face under a Click=========================================================
            Message::ViewportChanged(ViewportEvent::Clicked {
                x,
                y,
                aspect,
                height,
            }) => self.picked = self.view.pick_face((x, y), (aspect, height)),
            Message::ViewportChanged(event) => self.view.update(event),
            Message::FitPressed => self.view.fit(),
        }
    }

    // Hand the Mesh and the Colors of Its Faces to the View========================================
    pub fn draw(&mut self, theme: &Theme, backend: RenderBackend) {
        let ChartStyle {
            background_color, ..
        } = ChartStyle::new(theme, "", RESOLUTION);
        let display = ModelDisplay {
            backend,
            background: [background_color.0, background_color.1, background_color.2],
            line_thickness: 1,
            resolution: RESOLUTION,
            scale_factor: 1.0,
        };
        self.view.set_highlights(Highlights {
            faces: self.picked.map(|face| (face, PICKED_COLOR)).into_iter().collect(),
            ..Highlights::default()
        });
        self.view.show(0, &self.gear, display);
    }

    pub fn view(&self) -> Element<'_, Message> {
        self.view.get_view(
            Message::ViewportChanged,
            ViewParts {
                title: String::from("Click a Face to Color It"),
                on_fit: Some(Message::FitPressed),
                has_help: true,
                has_axes: true,
                pick: true,
                left: None,
            },
        )
    }
}
