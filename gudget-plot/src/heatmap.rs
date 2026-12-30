//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;

// Import Components from the Rayon Library=========================================================
use rayon::prelude::*;

// Import Components from the Ndarray Library=======================================================
use ndarray::Array2;

// Import the Test of a Flat Field from the Label Module============================================
use crate::label::is_flat_range;

// Import the Shared Types Constants and Helpers from the Chart Module==============================
use crate::chart::{
    AxisLabels, ChartStyle, HeatmapSpec, PlotError, PlotResult, PlotWindow, check_range,
    empty_handle,
};

// Import the Colorbar and the Drawing of the Cells beside It=======================================
use crate::cell_heatmap::get_cell_heatmap_handle;
use crate::colorbar_spec::ColorbarSpec;

//==================================================================================================
// Function Name: try_get_heatmap_handle
//   Description: Generate a heatmap from 2D data with a colorbar when a caption for it is given.
//     Edit Date: Dec 26th, 2026.
//==================================================================================================
fn try_get_heatmap_handle(
    data: &Array2<f64>,
    spec: HeatmapSpec,
    window: PlotWindow,
    labels: AxisLabels<'_>,
    colorbar: Option<&str>,
    style: ChartStyle<'_>,
) -> PlotResult<Handle> {
    // Bring the Values into the Order of the Cells Whatever Slice or Turned Table They Come from===
    let data = data.as_standard_layout();
    let HeatmapSpec {
        z_factor,
        colormap,
        include,
    } = spec;
    let (num_pixel_x, num_pixel_y) = data.dim();
    let font_color = style.font_color;

    // Slice the Data===============================================================================
    let data_slice = data.as_slice().ok_or(PlotError)?;

    // Scan for the Minimum and Maximum Values in Parallel==========================================
    let (raw_min, raw_max) = data_slice
        .par_iter()
        .fold(
            || (f64::INFINITY, f64::NEG_INFINITY),
            |(local_min, local_max), &val| {
                if val.is_finite() {
                    (local_min.min(val), local_max.max(val))
                } else {
                    (local_min, local_max)
                }
            },
        )
        .reduce(
            || (f64::INFINITY, f64::NEG_INFINITY),
            |(min1, max1), (min2, max2)| (min1.min(min2), max1.max(max2)),
        );

    // Widen the Range to Contain the Value That Must Stay Visible==================================
    let (raw_min, raw_max) = include.map_or((raw_min, raw_max), |value| {
        (raw_min.min(value), raw_max.max(value))
    });

    // Scale the Data Values by Their Factor========================================================
    let mut min_val = raw_min / z_factor;
    let mut max_val = raw_max / z_factor;
    let mut is_flat = false;

    // Provide a Safety Fallback for Empty Arrays or Flat Fields====================================
    if min_val > max_val {
        min_val = 0.0;
        max_val = 1.0;
    } else if is_flat_range(min_val, max_val) {
        is_flat = true;
        max_val = min_val + 1e-6;
    }

    // Refuse a Range Too Large for a Number========================================================
    check_range(&(min_val..max_val))?;

    // Calculate the Range of the Data Values=======================================================
    let val_range = max_val - min_val;

    // Label the Colorbar Ends and the Round Values between Them or a Flat Field Once===============
    let colorbar = colorbar.map(|caption| {
        ColorbarSpec::new((min_val, max_val), is_flat, caption, (colormap, font_color))
    });

    // Color Every Cell in Parallel with a Zero Fourth Byte for a Cell without a Value==============
    let colors: Vec<[u8; 4]> = data_slice
        .par_iter()
        .map(|&val| {
            if val.is_finite() {
                // Normalize the Value and Map It to an RGB Color===================================
                let display_val = val / z_factor;
                let norm = ((display_val - min_val) / val_range).clamp(0.0, 1.0);
                let [red, green, blue] = colormap.get_rgb(norm);
                [red, green, blue, 255]
            } else {
                // Leave NaN Values Out Completely==================================================
                [0; 4]
            }
        })
        .collect();

    // Draw the Cells beside the Colorbar===========================================================
    get_cell_heatmap_handle(
        &colors,
        (num_pixel_x, num_pixel_y),
        window,
        labels,
        style,
        colorbar.as_ref(),
    )
}

//==================================================================================================
// Function Name: get_heatmap_handle
//   Description: Draw the plot or return an empty image if the drawing fails.
//     Edit Date: Oct 22nd, 2026.
//==================================================================================================
pub fn get_heatmap_handle(
    data: &Array2<f64>,
    spec: HeatmapSpec,
    window: PlotWindow,
    labels: AxisLabels<'_>,
    colorbar: Option<&str>,
    style: ChartStyle<'_>,
) -> Handle {
    try_get_heatmap_handle(data, spec, window, labels, colorbar, style)
        .unwrap_or_else(|_| empty_handle())
}
