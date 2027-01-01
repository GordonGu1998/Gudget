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
use super::label::ColorScale;

// Import the Shared Types Constants and Helpers from the Chart Module==============================
use super::chart::{
    AxisLabels, ChartStyle, HeatmapSpec, PlotError, PlotResult, PlotWindow, check_range,
    empty_handle,
};

// Import the Colorbar and the Drawing of the Cells beside It=======================================
use super::axis::{Axis, Scale};
use super::cell_heatmap::get_cell_heatmap_handle;
use super::colorbar_spec::ColorbarSpec;

// Import the Values behind a Drawn Plot============================================================
use super::reading::{Chart, ChartData, Content, Name, TableValues};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Name of the Values of a Heatmap without a Caption=====================================
const VALUE_NAME: &str = "Value";

//==================================================================================================
// Function Name: draw_heatmap
//   Description: Draw 2D data with the place of the cells and the scale of their colors.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn draw_heatmap(
    data: &Array2<f64>,
    spec: HeatmapSpec,
    window: PlotWindow,
    labels: AxisLabels<'_>,
    colorbar: Option<&str>,
    style: ChartStyle<'_>,
) -> PlotResult<(Handle, [f32; 4], ColorScale)> {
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

    // Take the Range in the Unit Shown or from Zero to One without Any Value=======================
    let (first, last) = if raw_min > raw_max {
        (0.0, 1.0)
    } else {
        (raw_min / z_factor, raw_max / z_factor)
    };

    // Get the Scale of the Colors Whose Ends Swap for a Negative Factor============================
    let scale = ColorScale::new(first.min(last), first.max(last), style.noise);
    let (min_val, max_val) = (scale.low, scale.high);
    check_range(&(min_val..max_val))?;

    // Calculate the Range of the Data Values=======================================================
    let val_range = max_val - min_val;

    // Label the Colorbar Ends and the Round Values between Them or a Flat Field Once===============
    let colorbar =
        colorbar.map(|caption| ColorbarSpec::new(scale.clone(), caption, (colormap, font_color)));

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
    let (handle, area) = get_cell_heatmap_handle(
        &colors,
        (num_pixel_x, num_pixel_y),
        window,
        labels,
        style,
        colorbar.as_ref(),
    )?;
    Ok((handle, area, scale))
}

//==================================================================================================
// Function Name: get_heatmap_handle
//   Description: Draw the plot or return an empty image if the drawing fails.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Draws a heatmap as a picture.
///
/// It takes the same arguments as [`get_heatmap_chart`]. A plot that cannot be drawn gives an empty
/// image.
pub fn get_heatmap_handle(
    data: &Array2<f64>,
    spec: HeatmapSpec,
    window: PlotWindow,
    labels: AxisLabels<'_>,
    colorbar: Option<&str>,
    style: ChartStyle<'_>,
) -> Handle {
    draw_heatmap(data, spec, window, labels, colorbar, style)
        .map_or_else(|_| empty_handle(), |(handle, _, _)| handle)
}

//==================================================================================================
// Function Name: get_heatmap_chart
//   Description: Draw a heatmap that also shows the values under the mouse.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Draws a heatmap that also shows the values under the mouse. Show it with
/// [`ChartView`](super::chart_view::ChartView).
///
/// The first index of `data` runs along X and the second along Y. A cell that is not finite stays
/// empty. `colorbar` is the caption of the colorbar, or `None` for no colorbar.
pub fn get_heatmap_chart(
    data: &Array2<f64>,
    spec: HeatmapSpec,
    window: PlotWindow,
    labels: AxisLabels<'_>,
    colorbar: Option<&str>,
    style: ChartStyle<'_>,
) -> Chart {
    let axes = [&window.x_range, &window.y_range].map(|range| Axis {
        range: range.clone(),
        scale: Scale::Linear,
    });
    let Ok((handle, area, scale)) = draw_heatmap(data, spec, window, labels, colorbar, style)
    else {
        return Chart::default();
    };
    let table = TableValues {
        values: data.mapv(|value| value / spec.z_factor),
        name: Name::new(colorbar.unwrap_or(VALUE_NAME)),
        colormap: spec.colormap,
        scale,
    };
    Chart::new(
        handle,
        ChartData {
            area,
            aspect: style.width as f32 / style.height as f32,
            axes,
            names: [labels.x_label, labels.y_label].map(Name::new),
            content: Content::Table(table),
        },
    )
}
