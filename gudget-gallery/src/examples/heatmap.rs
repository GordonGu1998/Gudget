//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;
use iced::widget::stack;
use iced::{Alignment, Element, Theme};

// Import the Table of Values=======================================================================
use ndarray::Array2;

// Import the Menu in the Corner of the Plot========================================================
use gudget::overlay::get_overlay;
use gudget::pill::get_corner_menu;

// Import the Heatmap===============================================================================
use gudget_plot::allocated_image::AllocatedImage;
use gudget_plot::chart::{AxisLabels, ChartStyle, HeatmapSpec, PlotWindow, empty_handle};
use gudget_plot::colormap::ColorMap;
use gudget_plot::heatmap::get_heatmap_handle;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Number of Values along Each Side and the Side of the Picture in Pixels================
const NUM_CELL: usize = 600;
const RESOLUTION: u32 = 1200;

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    pub color_map: ColorMap,
    pub image: Option<(ColorMap, Theme, Handle)>,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            color_map: ColorMap::Viridis,
            image: None,
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    ColorMapSelected(ColorMap),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::ColorMapSelected(color_map) = message;
        self.color_map = color_map;
    }

    // Draw the Plot Again Only When Its Colors Change==============================================
    pub fn draw(&mut self, theme: &Theme) {
        let is_drawn = |(color_map, drawn, _): &(ColorMap, Theme, Handle)| {
            *color_map == self.color_map && drawn == theme
        };
        if self.image.as_ref().is_some_and(is_drawn) {
            return;
        }

        // Let Two Round Waves Meet=================================================================
        let field = Array2::from_shape_fn((NUM_CELL, NUM_CELL), |(column, row)| {
            let [x, y] = [column, row].map(|k| 20.0 * k as f64 / NUM_CELL as f64 - 10.0);
            let wave = |x0: f64| (2.5 * (x - x0).hypot(y)).cos();
            wave(-3.0) + wave(3.0)
        });
        let handle = get_heatmap_handle(
            &field,
            HeatmapSpec {
                z_factor: 1.0,
                colormap: self.color_map,
                include: None,
            },
            PlotWindow {
                x_range: -10.0..10.0,
                y_range: -10.0..10.0,
            },
            AxisLabels {
                x_label: "X [mm]",
                y_label: "Y [mm]",
            },
            Some("Height [mm]"),
            ChartStyle::new(theme, "Two Waves", RESOLUTION),
        );
        self.image = Some((self.color_map, theme.clone(), handle));
    }

    pub fn view(&self) -> Element<'_, Message> {
        let handle = self
            .image
            .as_ref()
            .map_or_else(empty_handle, |(_, _, handle)| handle.clone());
        let menu = get_corner_menu(
            &ColorMap::ALL[..],
            self.color_map,
            Message::ColorMapSelected,
        );
        stack![
            AllocatedImage::new(handle).square(),
            get_overlay(menu, Alignment::End, Alignment::End),
        ]
        .into()
    }
}
