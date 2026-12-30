//! Heatmaps, line plots and colorbars for programs built on Iced.
//!
//! A plot is drawn once into an image handle when its data change, then shown by [`AllocatedImage`]
//! at no cost per frame. Call [`backend::register_plot_fonts`] once before the first plot.
//!
//! [`AllocatedImage`]: allocated_image::AllocatedImage

pub mod allocated_image;
pub mod backend;
pub mod category_heatmap;
mod cell_edges;
mod cell_heatmap;
pub mod chart;
pub mod colorbar;
mod colorbar_spec;
pub mod colormap;
mod colormap_data;
pub mod heatmap;
pub mod label;
pub mod line_plot;
pub mod marker;
pub mod note;
pub mod scatter_plot;
