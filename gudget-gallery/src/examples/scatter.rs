//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;
use iced::{Element, Theme};

// Import the Scatter Plot==========================================================================
use gudget::plot::allocated_image::AllocatedImage;
use gudget::plot::chart::{AxisLabels, ChartStyle, empty_handle};
use gudget::plot::scatter_plot::{ScatterPlotData, ScatterPoint, get_scatter_plot_handle};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Side of the Picture in Pixels=========================================================
const RESOLUTION: u32 = 1200;

// Define the Name the Density the Stiffness the Color and the Radius of Each Material==============
const MATERIALS: [(&str, f64, f64, [u8; 3], u32); 6] = [
    ("Steel", 7.85, 205.0, [90, 120, 170], 16),
    ("Titanium", 4.43, 114.0, [120, 170, 120], 14),
    ("Aluminum", 2.70, 69.0, [200, 150, 80], 16),
    ("Magnesium", 1.77, 45.0, [170, 110, 170], 12),
    ("Alumina", 3.95, 370.0, [200, 100, 100], 14),
    ("Nylon", 1.14, 2.8, [110, 180, 190], 12),
];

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
        let points = MATERIALS.map(|(label, x, y, color, radius)| ScatterPoint {
            x,
            y,
            label,
            color,
            radius,
            is_chosen: label == "Titanium",
        });

        // Add the Lines on Which the Ratio of the Two Axes Is the Same=============================
        let handle = get_scatter_plot_handle(
            ScatterPlotData {
                points: &points,
                ratio_symbol: Some("E/ρ"),
            },
            AxisLabels {
                x_label: "Density [g/cm³]",
                y_label: "Elastic Modulus [GPa]",
            },
            ChartStyle::new(theme, "Materials", RESOLUTION),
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
