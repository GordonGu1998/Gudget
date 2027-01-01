//! Interactive 2D heatmaps, 1D line and scatter plots, and colorbars for Gudget and Iced.
//!
//! A plot is drawn once into an image handle when its data change, then shown by [`AllocatedImage`]
//! at no cost per frame. [`ChartView`] also shows the values under the mouse. Call
//! [`register_plot_fonts`] once before the first plot:
//!
//! ```no_run
//! use gudget::theme::ThemeOption;
//! use gudget::plot::backend::register_plot_fonts;
//! use gudget::plot::chart::{AxisLabels, ChartStyle};
//! use gudget::plot::chart_view::ChartView;
//! use gudget::plot::line_plot::{Line, LinesSpec, get_lines_chart};
//! use iced::theme::Mode;
//!
//! register_plot_fonts();
//! let theme = ThemeOption::Light.resolve(Mode::None);
//! let x = [0.0, 1.0, 2.0];
//! let y = [0.0, 1.0, 0.5];
//! let lines = [Line::new("Signal", &x, &y)];
//! let chart = get_lines_chart(
//!     LinesSpec {
//!         lines: &lines,
//!         ..LinesSpec::default()
//!     },
//!     AxisLabels {
//!         x_label: "Time [s]",
//!         y_label: "Amplitude",
//!     },
//!     ChartStyle::new(&theme, "Response", 800),
//! );
//! let _view: iced::Element<'_, ()> = ChartView::new(&chart).into();
//! ```
//!
//! [`AllocatedImage`]: crate::plot::allocated_image::AllocatedImage
//! [`ChartView`]: crate::plot::chart_view::ChartView
//! [`register_plot_fonts`]: crate::plot::backend::register_plot_fonts

/// The widget that shows a plot or any other image without a flicker.
pub mod allocated_image;
mod axes;
/// The scales of an axis.
pub mod axis;
/// The drawing backend and the fonts of the plots.
pub mod backend;
/// Heatmaps of categories, such as the materials of a part.
pub mod category_heatmap;
mod cell_edges;
mod cell_heatmap;
/// The settings shared by the plots, and tools to draw a plot of your own.
pub mod chart;
/// The widget that shows a plot with the values under the mouse.
pub mod chart_view;
/// The colorbar beside a 3D view.
pub mod colorbar;
mod colorbar_spec;
/// The color maps.
pub mod colormap;
mod colormap_data;
/// The heatmap of a table of numbers.
pub mod heatmap;
/// The texts of the numbers on an axis or a colorbar.
pub mod label;
/// The line plot.
pub mod line_plot;
/// The markers on the points of a plot.
pub mod marker;
/// Short notes written on a finished plot.
pub mod note;
/// A drawn plot and the values it holds.
pub mod reading;
/// The scatter plot with two logarithmic axes.
pub mod scatter_plot;
