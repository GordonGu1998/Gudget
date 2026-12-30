//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;

// Import Components from the Plotters Library======================================================
use plotters::drawing::IntoDrawingArea;
use plotters::prelude::{FontStyle, PathElement};
use plotters::style::Color;
use plotters::style::text_anchor::VPos;

// Import the Bitmap Backend That Draws the Text with the Corrected Glyph Placement=================
use crate::backend::PlotBackend;

// Import the Labels of the Axes from the Algorithms================================================
use crate::label::{LabelFormat, get_flat_margin, is_flat_range};

// Import the Shared Types Constants and Helpers from the Chart Module==============================
use crate::chart::{
    AXIS_TITLE_SIZE, AxisLabels, ChartStyle, MAX_MARK_SIZE, MarkerStyle, PlotResult,
    TICK_LABEL_SIZE, check_range, draw_marker_series, empty_handle, get_chart_builder,
    get_plot_font, get_rgb_buffer, get_rgba_handle, get_x_label_count, get_y_label_area,
    split_off_title,
};

//==================================================================================================
// Function Name: try_get_line_plot_handle
//   Description: Generate a line plot image handle with a marker at every point.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn try_get_line_plot_handle(
    x_values: &[f64],
    y_values: &[f64],
    marker: MarkerStyle,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> PlotResult<Handle> {
    let MarkerStyle {
        marker_type,
        size: marker_size,
        line_thickness,
    } = marker;
    let AxisLabels { x_label, y_label } = labels;
    let ChartStyle {
        background_color,
        font_color,
        title,
        width: img_width,
        height: img_height,
        noise,
    } = style;

    // Leave Out the Points without a Number on Either Axis=========================================
    let (x_values, y_values): (Vec<f64>, Vec<f64>) = x_values
        .iter()
        .zip(y_values)
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .unzip();
    let (x_values, y_values) = (&x_values[..], &y_values[..]);

    // Find the Axis Ranges Padding the Vertical One================================================
    let x_min = x_values.iter().copied().fold(f64::INFINITY, f64::min);
    let x_max = x_values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let y_low = y_values.iter().copied().fold(f64::INFINITY, f64::min);
    let y_high = y_values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let y_pad = if is_flat_range(y_low, y_high, noise) {
        get_flat_margin(y_low, noise)
    } else {
        0.05 * (y_high - y_low)
    };
    let (y_min, y_max) = (y_low - y_pad, y_high + y_pad);
    let (x_min, x_max) = if x_min == x_max {
        let margin = get_flat_margin(x_min, 0.0);
        (x_min - margin, x_max + margin)
    } else {
        (x_min, x_max)
    };
    check_range(&(x_min..x_max))?;
    check_range(&(y_min..y_max))?;

    // Show More Decimals on an Axis the Narrower Its Span Is=======================================
    let x_format = LabelFormat::for_axis(x_min, x_max);
    let y_format = LabelFormat::for_axis(y_min, y_max);

    // Widen the Label Area When the Labels Are Longer Than Usual===================================
    let y_label_area = get_y_label_area(&y_format.get_text(y_min), &y_format.get_text(y_max));

    // Prepare the Drawing Area=====================================================================
    // Declare a Mutable Buffer to Store the RGB Values for the Image-------------------------------
    let mut rgb_buffer = get_rgb_buffer((img_width, img_height))?;

    {
        let root =
            PlotBackend::with_buffer(&mut rgb_buffer, (img_width, img_height)).into_drawing_area();

        // Fill the Background Color================================================================
        root.fill(&background_color)?;

        // Draw the Title Centered So Its Top Edge Lands at the Margin==============================
        let plot_area = split_off_title(&root, title, font_color, VPos::Center)?;

        // Take Fewer Labels When Long Ones Would Touch=============================================
        let num_label = get_x_label_count(&plot_area, y_label_area, &(x_min..x_max), |value| {
            x_format.get_text(value)
        });

        // Build the Cartesian Chart================================================================
        let mut chart = get_chart_builder(&plot_area, y_label_area)
            .build_cartesian_2d(x_min..x_max, y_min..y_max)?;

        // Configure and Draw the Mesh==============================================================
        chart
            .configure_mesh()
            .x_desc(x_label)
            .y_desc(y_label)
            .axis_desc_style(get_plot_font(AXIS_TITLE_SIZE, FontStyle::Normal).color(&font_color))
            .label_style(get_plot_font(TICK_LABEL_SIZE, FontStyle::Normal).color(&font_color))
            .x_labels(num_label)
            .x_label_formatter(&|v: &f64| x_format.get_text(*v))
            .y_label_formatter(&|v: &f64| y_format.get_text(*v))
            .axis_style(font_color)
            .bold_line_style(font_color.mix(0.25))
            .light_line_style(font_color.mix(0.08))
            .draw()?;

        // Draw the Line through the Points=========================================================
        let points: Vec<(f64, f64)> = x_values
            .iter()
            .copied()
            .zip(y_values.iter().copied())
            .collect();
        chart.draw_series(std::iter::once(PathElement::new(
            points.clone(),
            font_color.stroke_width((line_thickness.clamp(0, MAX_MARK_SIZE) * 2) as u32),
        )))?;

        // Draw the Markers of the Type and the Size Chosen in the Line Plot Settings===============
        draw_marker_series(
            &mut chart,
            points.iter().copied(),
            marker_type,
            marker_size,
            font_color,
        )?;

        // Present the Chart to the Buffer==========================================================
        root.present()?;
    }

    // Return the Iced Image Handle=================================================================
    Ok(get_rgba_handle(&rgb_buffer, (img_width, img_height)))
}

//==================================================================================================
// Function Name: get_line_plot_handle
//   Description: Draw the plot or return an empty image if the drawing fails.
//     Edit Date: Oct 22nd, 2026.
//==================================================================================================
pub fn get_line_plot_handle(
    x_values: &[f64],
    y_values: &[f64],
    marker: MarkerStyle,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> Handle {
    try_get_line_plot_handle(x_values, y_values, marker, labels, style)
        .unwrap_or_else(|_| empty_handle())
}
