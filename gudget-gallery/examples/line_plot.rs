//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{center, image::Handle};
use iced::{Element, theme::Mode};

// Import the Theme and the Card====================================================================
use gudget::card::get_plot_card;
use gudget::fonts;
use gudget::theme::{ThemeOption, get_window_style};

// Import the Line Plot=============================================================================
use gudget_plot::allocated_image::AllocatedImage;
use gudget_plot::backend::register_plot_fonts;
use gudget_plot::chart::{AxisLabels, ChartStyle, MarkerStyle};
use gudget_plot::line_plot::get_line_plot_handle;
use gudget_plot::marker::MarkerType;

//==================================================================================================
// State
//==================================================================================================
struct App {
    image: Handle,
}

impl Default for App {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        let x: Vec<f64> = (0..=40).map(|k| f64::from(k) / 4.0).collect();
        let y: Vec<f64> = x.iter().map(|x| x.sin()).collect();

        // Draw the Plot Once Since Its Data Never Change===========================================
        let theme = ThemeOption::Light.resolve(Mode::None);
        let image = get_line_plot_handle(
            &x,
            &y,
            MarkerStyle {
                marker_type: MarkerType::Circle,
                size: 6,
                line_thickness: 3,
            },
            AxisLabels {
                x_label: "Time [s]",
                y_label: "Height [mm]",
            },
            ChartStyle::new(&theme, "Wave", 1200),
        );
        Self { image }
    }
}

//==================================================================================================
// Implementation
//==================================================================================================
impl App {
    fn update(&mut self, _message: ()) {}

    fn view(&self) -> Element<'_, ()> {
        let plot = AllocatedImage::new(self.image.clone()).square();
        center(get_plot_card(plot.into())).padding(16).into()
    }
}

//==================================================================================================
// Function Name: main
//   Description: Open a window with a line plot.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn main() -> iced::Result {
    // Give the Plots Their Typeface before the First One Is Drawn==================================
    register_plot_fonts();
    let app = iced::application(App::default, App::update, App::view)
        .default_font(fonts::REGULAR)
        .theme(|_: &App| ThemeOption::Light.resolve(Mode::None))
        .style(|_: &App, theme| get_window_style(theme));
    fonts::BYTES
        .iter()
        .fold(app, |app, bytes| app.font(*bytes))
        .run()
}
