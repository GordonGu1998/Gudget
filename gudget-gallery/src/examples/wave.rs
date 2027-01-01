//==================================================================================================
// Import
//==================================================================================================
// Import the Shared Pointer to a Mesh==============================================================
use std::sync::Arc;

// Import Components from the Iced Library==========================================================
use iced::widget::{container, stack};
use iced::{Alignment, Element, Length, Padding, Theme};

// Import the Menu over the View====================================================================
use gudget::overlay::{OVERLAY_GAP, get_overlay};
use gudget::pill::get_corner_menu;

// Import the 3D View===============================================================================
use gudget::model::mesh::Mesh3D;
use gudget::model::model_view::{ModelDisplay, ModelView, ViewParts};
use gudget::model::render_backend::RenderBackend;
use gudget::model::viewport::ViewportEvent;

// Import the Colors of the Theme and the Colorbar==================================================
use gudget::plot::chart::ChartStyle;
use gudget::plot::colorbar::{Colorbar, get_center_shift};
use gudget::plot::colormap::ColorMap;

// Import the Wave==================================================================================
use crate::model::get_wave;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Side of a Picture Drawn on the Processor in Pixels====================================
const RESOLUTION: u32 = 1200;

// Define the Lowest and the Highest Value of the Colorbar==========================================
const HEIGHT_RANGE: (f64, f64) = (-0.25, 1.0);

// Define the Side of the View and the Room above and below the Colorbar============================
const VIEW_SIDE: u32 = 700;
const COLORBAR_ROOM: f32 = 72.0;

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Chosen Color Map==================================================================
    pub color_map: ColorMap,

    // Build the Wave When It Is First Shown========================================================
    pub wave: Option<(ColorMap, Arc<Mesh3D>)>,

    // Define the View of the Wave==================================================================
    pub view: ModelView,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            color_map: ColorMap::Viridis,
            wave: None,
            view: ModelView::default(),
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Color Map=========================================================
    ColorMapSelected(ColorMap),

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
            Message::ColorMapSelected(color_map) => self.color_map = color_map,
            Message::ViewportChanged(event) => self.view.update(event),
            Message::FitPressed => self.view.fit(),
        }
    }

    // Color the Mesh Again Only for Another Color Map==============================================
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
        let color_map = self.color_map;
        let wave = match &self.wave {
            Some((drawn, wave)) if *drawn == color_map => Arc::clone(wave),
            _ => Arc::new(get_wave(color_map)),
        };
        self.view
            .set_view_shift(get_center_shift(VIEW_SIDE, 1.0, OVERLAY_GAP));
        self.view.show(0, &wave, display);
        self.wave = Some((color_map, wave));
    }

    pub fn view(&self) -> Element<'_, Message> {
        let model = self.view.get_view(
            Message::ViewportChanged,
            ViewParts {
                title: String::from("Wave Height"),
                on_fit: Some(Message::FitPressed),
                has_help: true,
                has_axes: true,
                pick: false,
                left: None,
            },
        );

        // Lay the Colorbar and the Menu of Its Colors over the Right Edge==========================
        let bar = Colorbar::new(HEIGHT_RANGE, 0.0, self.color_map, "Height [mm]", 1.0).view();
        let bar = container(bar)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::End)
            .padding(Padding {
                top: COLORBAR_ROOM,
                right: OVERLAY_GAP,
                bottom: COLORBAR_ROOM,
                left: 0.0,
            });
        let menu = get_corner_menu(
            &ColorMap::ALL[..],
            self.color_map,
            Message::ColorMapSelected,
        );
        let menu = get_overlay(menu, Alignment::End, Alignment::Start);
        stack![model, bar, menu].into()
    }
}
