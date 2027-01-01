//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Plotters Library======================================================
use plotters::chart::{ChartBuilder, ChartContext};
use plotters::coord::Shift;
use plotters::prelude::{Cartesian2d, DrawingArea, DrawingBackend, FontStyle, RGBColor};
use plotters::style::Color;

// Import the Axis with Its Labels==================================================================
use super::axis::{Axis, MAX_LABEL_COUNT, Scale};

// Import the Shared Types Constants and Helpers from the Chart Module==============================
use super::chart::{
    AXIS_TITLE_SIZE, AxisLabels, PlotResult, TICK_LABEL_SIZE, get_plot_font, get_x_label_count,
    get_y_label_area,
};

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_axis_label_area
//   Description: Get the width of the vertical label area of an axis by its labels.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub(crate) fn get_axis_label_area(axis: &Axis) -> u32 {
    match axis.scale {
        Scale::Linear => {
            let [low, high] = [axis.range.start, axis.range.end];
            get_y_label_area(&axis.get_label(low), &axis.get_label(high))
        }
        Scale::Logarithmic => get_y_label_area(&axis.get_longest_label(), ""),
    }
}

//==================================================================================================
// Function Name: draw_axes
//   Description: Build the chart and draw both axes with their labels and the grid.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub(crate) fn draw_axes<'a, DB: DrawingBackend>(
    area: &DrawingArea<DB, Shift>,
    builder: &mut ChartBuilder<'a, '_, DB>,
    [x_axis, y_axis]: [&Axis; 2],
    labels: AxisLabels<'_>,
    font_color: RGBColor,
) -> PlotResult<ChartContext<'a, DB, Cartesian2d<Axis, Axis>>> {
    // Take Fewer Labels When Long Ones Would Touch=================================================
    let num_label = if x_axis.is_even() {
        let y_label_area = get_axis_label_area(y_axis);
        get_x_label_count(area, y_label_area, &x_axis.range, |value| {
            x_axis.get_label(value)
        })
    } else {
        MAX_LABEL_COUNT
    };

    // Build the Cartesian Chart====================================================================
    let mut chart = builder.build_cartesian_2d(x_axis.clone(), y_axis.clone())?;

    // Configure and Draw the Mesh==================================================================
    chart
        .configure_mesh()
        .x_desc(labels.x_label)
        .y_desc(labels.y_label)
        .axis_desc_style(get_plot_font(AXIS_TITLE_SIZE, FontStyle::Normal).color(&font_color))
        .label_style(get_plot_font(TICK_LABEL_SIZE, FontStyle::Normal).color(&font_color))
        .x_labels(num_label)
        .x_label_formatter(&|value: &f64| x_axis.get_label(*value))
        .y_label_formatter(&|value: &f64| y_axis.get_label(*value))
        .axis_style(font_color)
        .bold_line_style(font_color.mix(0.25))
        .light_line_style(font_color.mix(0.08))
        .draw()?;
    Ok(chart)
}
