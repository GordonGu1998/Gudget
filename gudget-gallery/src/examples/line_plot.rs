//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::stack;
use iced::{Alignment, Element, Theme};

// Import the Menu in the Corner of the Plot========================================================
use gudget::overlay::get_overlay;
use gudget::pill::get_corner_menu;

// Import the Line Plot=============================================================================
use gudget::plot::axis::Scale;
use gudget::plot::chart::{AxisLabels, ChartStyle};
use gudget::plot::chart_view::ChartView;
use gudget::plot::line_plot::{Line, LinesSpec, get_lines_chart};
use gudget::plot::reading::Chart;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Side of the Picture in Pixels=========================================================
const RESOLUTION: u32 = 1200;

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Scale of Both Axes================================================================
    pub scale: Scale,

    // Define the Chart with the Choices It Is Drawn With===========================================
    pub chart: Option<(Scale, Theme, Chart)>,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            scale: Scale::Logarithmic,
            chart: None,
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Scale=============================================================
    ScaleSelected(Scale),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::ScaleSelected(scale) = message;
        self.scale = scale;
    }

    // Draw the Plot Again Only When Its Axes or Its Colors Change==================================
    pub fn draw(&mut self, theme: &Theme) {
        let is_drawn = |(scale, drawn, _): &(Scale, Theme, Chart)| {
            *scale == self.scale && drawn == theme
        };
        if self.chart.as_ref().is_some_and(is_drawn) {
            return;
        }

        // Shake a Spring with More and More Damping================================================
        let speeds: Vec<f64> = (0..=600)
            .map(|k| 10_f64.powf(f64::from(k) / 300.0 - 1.0))
            .collect();
        let get_swing = |damping: f64| -> Vec<f64> {
            let swing = |r: &f64| (1.0 - r * r).hypot(2.0 * damping * r).recip();
            speeds.iter().map(swing).collect()
        };
        let swings = [0.02, 0.1, 0.3, 0.7].map(get_swing);
        let lines = [
            Line::new("Damping 0.02", &speeds, &swings[0]),
            Line::new("Damping 0.10", &speeds, &swings[1]),
            Line::new("Damping 0.30", &speeds, &swings[2]),
            Line::new("Damping 0.70", &speeds, &swings[3]),
        ];
        let chart = get_lines_chart(
            LinesSpec {
                lines: &lines,
                x_scale: self.scale,
                y_scale: self.scale,
                ..LinesSpec::default()
            },
            AxisLabels {
                x_label: "Frequency [Hz]",
                y_label: "Swing [mm]",
            },
            ChartStyle::new(theme, "Resonance", RESOLUTION),
        );
        self.chart = Some((self.scale, theme.clone(), chart));
    }

    pub fn view(&self) -> Element<'_, Message> {
        let chart = self.chart.as_ref().map(|(_, _, chart)| chart.clone());
        let menu = get_corner_menu(&Scale::ALL[..], self.scale, Message::ScaleSelected);
        stack![
            ChartView::new(&chart.unwrap_or_default()),
            get_overlay(menu, Alignment::End, Alignment::End),
        ]
        .into()
    }
}
