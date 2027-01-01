//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::center;
use iced::{Element, theme::Mode};

// Import the Theme and the Card====================================================================
use gudget::card::get_plot_card;
use gudget::fonts;
use gudget::theme::{ThemeOption, get_window_style};

// Import the Line Plot=============================================================================
use gudget::plot::backend::register_plot_fonts;
use gudget::plot::chart::{AxisLabels, ChartStyle};
use gudget::plot::chart_view::ChartView;
use gudget::plot::line_plot::{Line, LinesSpec, get_lines_chart};
use gudget::plot::reading::Chart;

//==================================================================================================
// State
//==================================================================================================
struct App {
    chart: Chart,
}

impl Default for App {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        // Let a Spring Swing with Little and with Much Damping=====================================
        let time: Vec<f64> = (0..=300).map(|k| f64::from(k) / 15.0).collect();
        let get_swing = |damping: f64| -> Vec<f64> {
            let swing = |t: &f64| (-damping * t).exp() * t.cos();
            time.iter().map(swing).collect()
        };
        let (little, much) = (get_swing(0.05), get_swing(0.3));

        // Draw the Plot Once Since Its Data Never Change===========================================
        let theme = ThemeOption::Light.resolve(Mode::None);
        let lines = [
            Line::new("Little Damping", &time, &little),
            Line::new("Much Damping", &time, &much),
        ];
        let chart = get_lines_chart(
            LinesSpec {
                lines: &lines,
                ..LinesSpec::default()
            },
            AxisLabels {
                x_label: "Time [s]",
                y_label: "Height [mm]",
            },
            ChartStyle::new(&theme, "Spring", 1200),
        );
        Self { chart }
    }
}

//==================================================================================================
// Implementation
//==================================================================================================
impl App {
    fn update(&mut self, _message: ()) {}

    fn view(&self) -> Element<'_, ()> {
        let plot = ChartView::new(&self.chart);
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
