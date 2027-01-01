//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::center;
use iced::{Element, theme::Mode};

// Import the Table of Values=======================================================================
use ndarray::Array2;

// Import the Theme and the Card====================================================================
use gudget::card::get_plot_card;
use gudget::fonts;
use gudget::theme::{ThemeOption, get_window_style};

// Import the Heatmap===============================================================================
use gudget::plot::backend::register_plot_fonts;
use gudget::plot::chart::{AxisLabels, ChartStyle, HeatmapSpec, PlotWindow};
use gudget::plot::chart_view::ChartView;
use gudget::plot::colormap::ColorMap;
use gudget::plot::heatmap::get_heatmap_chart;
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
        // Fill the Table with X along Its First and Y along Its Second Index=======================
        let field = Array2::from_shape_fn((400, 400), |(column, row)| {
            let [x, y] = [column, row].map(|k| k as f64 / 20.0 - 10.0);
            x.hypot(y).cos()
        });

        // Draw the Plot Once Since Its Data Never Change===========================================
        let theme = ThemeOption::Light.resolve(Mode::None);
        let chart = get_heatmap_chart(
            &field,
            HeatmapSpec {
                z_factor: 1.0,
                colormap: ColorMap::Viridis,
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
            ChartStyle::new(&theme, "Round Wave", 1200),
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
//   Description: Open a window with a heatmap.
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
