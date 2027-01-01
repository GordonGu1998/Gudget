//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;
use iced::{Element, Theme};

// Import the Table of Values=======================================================================
use ndarray::Array2;

// Import the Heatmap of Categories=================================================================
use gudget::plot::allocated_image::AllocatedImage;
use gudget::plot::category_heatmap::get_category_heatmap_handle;
use gudget::plot::chart::{AxisLabels, CategorySpec, ChartStyle, PlotWindow, empty_handle};
use gudget::plot::colormap::ColorMap;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Number of Values along Each Side and the Side of the Picture in Pixels================
const NUM_CELL: usize = 600;
const RESOLUTION: u32 = 1200;

//==================================================================================================
// State
//==================================================================================================
#[derive(Default)]
pub struct Example {
    // Define the Picture with the Theme It Is Drawn In=============================================
    pub image: Option<(Theme, Handle)>,
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {}
    }

    // Draw the Plot Again Only When Its Colors Change==============================================
    pub fn draw(&mut self, theme: &Theme) {
        if self.image.as_ref().is_some_and(|(drawn, _)| drawn == theme) {
            return;
        }

        // Sort the Height of a Wave into Three Categories Counted from Zero========================
        let classes = Array2::from_shape_fn((NUM_CELL, NUM_CELL), |(column, row)| {
            let [x, y] = [column, row].map(|k| 20.0 * k as f64 / NUM_CELL as f64 - 10.0);
            let height = (0.8 * x).sin() + (0.8 * y).cos();
            ((height + 2.0) * 0.75).floor().clamp(0.0, 2.0)
        });
        let names = ["Valley", "Slope", "Hill"].map(String::from);
        let handle = get_category_heatmap_handle(
            &classes,
            CategorySpec {
                names: &names,
                colormap: ColorMap::Viridis,
                highlight: None,
                legend: Some("Height"),
            },
            PlotWindow {
                x_range: -10.0..10.0,
                y_range: -10.0..10.0,
            },
            AxisLabels {
                x_label: "X [mm]",
                y_label: "Y [mm]",
            },
            ChartStyle::new(theme, "Hills and Valleys", RESOLUTION),
        );
        self.image = Some((theme.clone(), handle));
    }

    pub fn view(&self) -> Element<'_, Message> {
        let handle = self
            .image
            .as_ref()
            .map_or_else(empty_handle, |(_, handle)| handle.clone());
        AllocatedImage::new(handle).square().into()
    }
}
