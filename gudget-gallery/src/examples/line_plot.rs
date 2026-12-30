//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;
use iced::widget::stack;
use iced::{Alignment, Element, Theme};

// Import the Menu in the Corner of the Plot========================================================
use gudget::overlay::get_overlay;
use gudget::pill::get_corner_menu;

// Import the Line Plot=============================================================================
use gudget_plot::allocated_image::AllocatedImage;
use gudget_plot::chart::{AxisLabels, ChartStyle, MarkerStyle, empty_handle};
use gudget_plot::line_plot::get_line_plot_handle;
use gudget_plot::marker::MarkerType;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Side of the Picture in Pixels=========================================================
const RESOLUTION: u32 = 1200;

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    pub marker: MarkerType,
    pub image: Option<(MarkerType, Theme, Handle)>,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            marker: MarkerType::Circle,
            image: None,
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    MarkerSelected(MarkerType),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::MarkerSelected(marker) = message;
        self.marker = marker;
    }

    // Draw the Plot Again Only When Its Marker or Its Colors Change================================
    pub fn draw(&mut self, theme: &Theme) {
        let is_drawn = |(marker, drawn, _): &(MarkerType, Theme, Handle)| {
            *marker == self.marker && drawn == theme
        };
        if self.image.as_ref().is_some_and(is_drawn) {
            return;
        }

        // Let a Wave Fade with Time================================================================
        let time: Vec<f64> = (0..=60).map(|k| f64::from(k) / 6.0).collect();
        let height: Vec<f64> = time
            .iter()
            .map(|time| (-0.3 * time).exp() * (2.0 * time).cos())
            .collect();
        let handle = get_line_plot_handle(
            &time,
            &height,
            MarkerStyle {
                marker_type: self.marker,
                size: 6,
                line_thickness: 3,
            },
            AxisLabels {
                x_label: "Time [s]",
                y_label: "Height [mm]",
            },
            ChartStyle::new(theme, "Damped Wave", RESOLUTION),
        );
        self.image = Some((self.marker, theme.clone(), handle));
    }

    pub fn view(&self) -> Element<'_, Message> {
        let handle = self
            .image
            .as_ref()
            .map_or_else(empty_handle, |(_, _, handle)| handle.clone());
        let menu = get_corner_menu(&MarkerType::ALL[..], self.marker, Message::MarkerSelected);
        stack![
            AllocatedImage::new(handle).square(),
            get_overlay(menu, Alignment::End, Alignment::End),
        ]
        .into()
    }
}
