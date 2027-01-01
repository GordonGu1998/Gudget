//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::stack;
use iced::{Alignment, Element, Theme};

// Import the Table of Values=======================================================================
use ndarray::Array2;

// Import the Menu in the Corner of the Plot========================================================
use gudget::overlay::get_overlay;
use gudget::pill::get_corner_menu;

// Import the Heatmap===============================================================================
use gudget::plot::chart::{AxisLabels, ChartStyle, HeatmapSpec, PlotWindow};
use gudget::plot::chart_view::ChartView;
use gudget::plot::colormap::ColorMap;
use gudget::plot::heatmap::get_heatmap_chart;
use gudget::plot::reading::Chart;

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
    // Define the Chosen Color Map==================================================================
    pub color_map: ColorMap,

    // Define the Chart with the Choices It Is Drawn With===========================================
    pub chart: Option<(ColorMap, Theme, Chart)>,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            color_map: ColorMap::Viridis,
            chart: None,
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
        let is_drawn = |(color_map, drawn, _): &(ColorMap, Theme, Chart)| {
            *color_map == self.color_map && drawn == theme
        };
        if self.chart.as_ref().is_some_and(is_drawn) {
            return;
        }

        // Let Two Round Waves Meet=================================================================
        let field = Array2::from_shape_fn((NUM_CELL, NUM_CELL), |(column, row)| {
            let [x, y] = [column, row].map(|k| 20.0 * k as f64 / NUM_CELL as f64 - 10.0);
            let wave = |x0: f64| (2.5 * (x - x0).hypot(y)).cos();
            wave(-3.0) + wave(3.0)
        });
        let chart = get_heatmap_chart(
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
        self.chart = Some((self.color_map, theme.clone(), chart));
    }

    pub fn view(&self) -> Element<'_, Message> {
        let chart = self.chart.as_ref().map(|(_, _, chart)| chart.clone());
        let menu = get_corner_menu(
            &ColorMap::ALL[..],
            self.color_map,
            Message::ColorMapSelected,
        );
        stack![
            ChartView::new(&chart.unwrap_or_default()),
            get_overlay(menu, Alignment::End, Alignment::End),
        ]
        .into()
    }
}
