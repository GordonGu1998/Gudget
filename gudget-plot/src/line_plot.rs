//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Color as ThemeColor;
use iced::widget::image::Handle;

// Import Components from the Plotters Library======================================================
use plotters::coord::Shift;
use plotters::drawing::{DrawingArea, IntoDrawingArea};
use plotters::prelude::{DrawingBackend, FontStyle, PathElement, RGBColor, Rectangle};
use plotters::style::Color;
use plotters::style::text_anchor::VPos;

// Import the Range of an Axis from the Standard Library============================================
use std::ops::Range;

// Import the Colors of the Lines===================================================================
use gudget::theme::get_line_colors;

// Import the Bitmap Backend That Draws the Text with the Corrected Glyph Placement=================
use crate::backend::PlotBackend;

// Import the Axes and Their Labels=================================================================
use crate::axes::{draw_axes, get_axis_label_area};
use crate::axis::{Axis, Scale};
use crate::label::{get_flat_margin, is_flat_range};
use crate::marker::MarkerType;

// Import the Shared Types Constants and Helpers from the Chart Module==============================
use crate::chart::{
    AxisLabels, CHART_MARGIN, ChartStyle, MAX_MARK_SIZE, MarkerStyle, PlotResult, TICK_LABEL_SIZE,
    TITLE_GAP, check_range, draw_marker_series, get_area_shares, get_chart_builder, get_plot_font,
    get_rgb_buffer, get_rgb_color, get_rgba_handle, split_off_title,
};

// Import the Values behind a Drawn Plot============================================================
use crate::reading::{Chart, ChartData, Content, LineValues, Name};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Space above and below the Lines as a Share of Their Range=============================
const Y_PAD_SHARE: f64 = 0.05;

// Define the Most Pixels a Line Goes Up and Down before Only Its Ends per Column Are Drawn=========
const MOST_TRAVEL: f64 = 1.0e6;

// Define How Many Half Strokes the Inner Edge of a Corner May Reach================================
const LONGEST_CORNER: f64 = 2.0;

// Define the Decades below and above the Only Value of a Logarithmic Axis==========================
const FLAT_DECADES: f64 = 0.5;

// Define the Space above the Names of the Lines and between the Names and the Chart in Pixels======
const LEGEND_TOP: i32 = 36;
const LEGEND_GAP: u32 = 18;

// Define the Height of a Row of Names and the Largest Share of the Picture for All Rows============
const LEGEND_ROW_HEIGHT: i32 = 36;
const LEGEND_SHARE: u32 = 4;

// Define the Length and the Thickness of the Stroke before a Name in Pixels========================
const KEY_LENGTH: i32 = 44;
const KEY_THICKNESS: i32 = 6;

// Define the Middle of the Stroke below the Top of Its Name in Pixels==============================
const KEY_DROP: i32 = 10;

// Define the Gap behind the Stroke and the Gap between Two Names in Pixels=========================
const KEY_GAP: i32 = 14;
const NAME_GAP: i32 = 44;

//==================================================================================================
// State
//==================================================================================================
// Declare a Line of a Plot=========================================================================
/// One line of a plot.
#[derive(Debug, Clone, Copy)]
pub struct Line<'a> {
    // Define the Name in the Legend and beside the Values under the Mouse==========================
    /// The name in the legend and beside the values under the mouse.
    pub name: &'a str,

    // Define the Points============================================================================
    /// The X values of the points.
    pub x: &'a [f64],

    // Define the Y Values of the Points============================================================
    /// The Y values of the points.
    pub y: &'a [f64],

    // Define a Color of Its Own Instead of the Next One in the Fixed Order=========================
    /// A color of its own, or `None` for the next one of the six standard colors.
    pub color: Option<ThemeColor>,
}

// Declare the Lines of a Plot with the Look of Their Points and the Scales of the Axes=============
/// The lines of a plot with their look and their axes.
///
/// Use `..LinesSpec::default()` for the parts you do not set.
#[derive(Debug, Clone, Copy)]
pub struct LinesSpec<'a> {
    // Define the Lines=============================================================================
    /// The lines.
    pub lines: &'a [Line<'a>],

    // Define the Look of the Points and the Lines==================================================
    /// The look of the points and the lines.
    pub marker: MarkerStyle,

    // Define the Scale of the Horizontal Axis======================================================
    /// The scale of the horizontal axis.
    pub x_scale: Scale,

    // Define the Scale of the Vertical Axis========================================================
    /// The scale of the vertical axis.
    pub y_scale: Scale,

    // Define Whether the Names of Two or More Lines Stand above the Plot===========================
    /// Whether a legend stands above the plot. A single line never gets one.
    pub has_legend: bool,
}

// Declare a Line Ready to Draw with Only the Points That Have a Place==============================
struct DrawnLine<'a> {
    // Define the Name in the Legend================================================================
    name: &'a str,

    // Define the Color of the Line=================================================================
    color: RGBColor,

    // Define the Points Which Have a Place on the Axes=============================================
    points: Vec<(f64, f64)>,
}

// Declare a Row of the Legend with the Width of All Names and of Each One==========================
struct LegendRow<'a> {
    // Define the Width of the Row in Pixels========================================================
    width: i32,

    // Define the Lines with the Widths of Their Names==============================================
    names: Vec<(&'a DrawnLine<'a>, i32)>,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl<'a> Line<'a> {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    /// A line from its name and its points, in the next standard color.
    pub fn new(name: &'a str, x: &'a [f64], y: &'a [f64]) -> Self {
        Self {
            name,
            x,
            y,
            color: None,
        }
    }

    //==============================================================================================
    // Function Name: color
    //   Description: Give the line a color of its own.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// Gives the line a color of its own.
    pub fn color(mut self, color: ThemeColor) -> Self {
        self.color = Some(color);
        self
    }
}

impl Default for LinesSpec<'_> {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            lines: &[],
            marker: MarkerStyle {
                marker_type: MarkerType::Circle,
                size: 0,
                line_thickness: 3,
            },
            x_scale: Scale::Linear,
            y_scale: Scale::Linear,
            has_legend: true,
        }
    }
}

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_line_color
//   Description: Get the color of a line which is the one of the texts after the last in the order.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_line_color(line: &Line<'_>, index: usize, style: &ChartStyle<'_>) -> RGBColor {
    let brightness = |color: RGBColor| u32::from(color.0) + u32::from(color.1) + u32::from(color.2);
    let is_dark = brightness(style.background_color) < brightness(style.font_color);
    line.color
        .or_else(|| get_line_colors(is_dark).get(index).copied())
        .map_or(style.font_color, get_rgb_color)
}

//==================================================================================================
// Function Name: get_ends
//   Description: Get the smallest and the largest of some values.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_ends(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
        (low.min(value), high.max(value))
    })
}

//==================================================================================================
// Function Name: get_x_axis
//   Description: Get the horizontal axis from the first to the last value.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_x_axis(values: impl Iterator<Item = f64>, scale: Scale) -> Axis {
    let (low, high) = get_ends(values);
    let range = if low == high {
        get_flat_axis_range(low, scale, 0.0)
    } else {
        low..high
    };
    Axis { range, scale }
}

//==================================================================================================
// Function Name: get_y_axis
//   Description: Get the vertical axis with some space below and above the values.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_y_axis(values: impl Iterator<Item = f64>, scale: Scale, noise: f64) -> Axis {
    let (low, high) = get_ends(values);
    let range = if is_flat_range(low, high, noise) {
        get_flat_axis_range(low, scale, noise).start..get_flat_axis_range(high, scale, noise).end
    } else if scale == Scale::Linear {
        let pad = Y_PAD_SHARE * (high - low);
        low - pad..high + pad
    } else {
        let [low, high] = [low, high].map(|value| scale.get_even(value));
        let pad = Y_PAD_SHARE * (high - low);
        scale.get_value(low - pad)..scale.get_value(high + pad)
    };
    Axis { range, scale }
}

//==================================================================================================
// Function Name: get_flat_axis_range
//   Description: Get the range around the only value of an axis.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_flat_axis_range(value: f64, scale: Scale, noise: f64) -> Range<f64> {
    match scale {
        Scale::Linear => {
            let margin = get_flat_margin(value, noise);
            value - margin..value + margin
        }
        Scale::Logarithmic => {
            let factor = scale.get_value(FLAT_DECADES);
            value / factor..value * factor
        }
    }
}

//==================================================================================================
// Function Name: get_drawn_points
//   Description: Get the points to draw which are the ends of every column of a jumping line.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_drawn_points(
    points: &[(f64, f64)],
    [x_axis, y_axis]: [&Axis; 2],
    (width, height): (u32, u32),
) -> Vec<(f64, f64)> {
    // Draw Every Point of a Line Which Goes Up and Down Little=====================================
    let travel: f64 = points
        .windows(2)
        .map(|pair| (y_axis.get_place(pair[1].1) - y_axis.get_place(pair[0].1)).abs())
        .sum();
    if travel * f64::from(height) <= MOST_TRAVEL {
        return points.to_vec();
    }

    // Keep the Lowest and the Highest Point of Every Column of Pixels in Their Order===============
    let get_column = |point: &(f64, f64)| (x_axis.get_place(point.0) * f64::from(width)) as i64;
    points
        .chunk_by(|first, second| get_column(first) == get_column(second))
        .flat_map(|column| {
            let mut ends = [column[0]; 2];
            let mut is_rising = true;
            for &point in column {
                if point.1 < ends[0].1 {
                    ends[0] = point;
                    is_rising = false;
                }
                if point.1 > ends[1].1 {
                    ends[1] = point;
                    is_rising = true;
                }
            }
            let [low, high] = ends;
            let ordered = if is_rising { [low, high] } else { [high, low] };
            ordered.into_iter().take(column.len())
        })
        .collect()
}

//==================================================================================================
// Function Name: split_at_spikes
//   Description: Split a line at each corner too sharp for the drawing library to join.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn split_at_spikes(
    points: &[(f64, f64)],
    pixels: &[(i32, i32)],
    radius: f64,
) -> Vec<Vec<(f64, f64)>> {
    let mut pieces = vec![Vec::with_capacity(points.len())];
    let mut corner: [Option<(i32, i32)>; 2] = [None; 2];
    for (index, (&point, &pixel)) in points.iter().zip(pixels).enumerate() {
        // Start a New Piece at the Corner before This Point========================================
        if corner[1] != Some(pixel) {
            if let [Some(before), Some(at)] = corner
                && is_spike(before, at, pixel, radius)
            {
                pieces.push(vec![points[index - 1]]);
            }
            corner = [corner[1], Some(pixel)];
        }
        if let Some(piece) = pieces.last_mut() {
            piece.push(point);
        }
    }
    pieces
}

//==================================================================================================
// Function Name: is_spike
//   Description: Check whether the inner edge of a corner reaches past one of its two sides.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn is_spike(before: (i32, i32), at: (i32, i32), after: (i32, i32), radius: f64) -> bool {
    let get_side = |end: (i32, i32)| [f64::from(end.0 - at.0), f64::from(end.1 - at.1)];
    let [first, second] = [get_side(before), get_side(after)];
    let [length, other] = [first, second].map(|side| side[0].hypot(side[1]));
    let cosine = (first[0] * second[0] + first[1] * second[1]) / (length * other);
    let reach = radius / (0.5 * (1.0 - cosine)).max(0.0).sqrt();
    reach > LONGEST_CORNER * radius && reach > length.min(other)
}

//==================================================================================================
// Function Name: draw_legend
//   Description: Draw the names in centered rows and give the area below them.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn draw_legend<DB: DrawingBackend>(
    area: &DrawingArea<DB, Shift>,
    lines: &[DrawnLine<'_>],
    y_label_area: u32,
    font_color: RGBColor,
) -> PlotResult<DrawingArea<DB, Shift>> {
    let font = get_plot_font(TICK_LABEL_SIZE, FontStyle::Normal).color(&font_color);
    let (width, height) = area.dim_in_pixel();
    let side_margin = (TITLE_GAP + CHART_MARGIN) as i32 / 2;
    let left_end = side_margin + y_label_area as i32;
    let right_end = width as i32 - side_margin;

    // Start a New Row When the Next Name Does Not Fit beside the Others============================
    let mut rows: Vec<LegendRow<'_>> = Vec::new();
    for line in lines {
        let text_width = area
            .estimate_text_size(line.name, &font)
            .map_or(0, |size| size.0 as i32);
        let length = KEY_LENGTH + KEY_GAP + text_width;
        match rows.last_mut() {
            Some(row) if row.width + NAME_GAP + length <= right_end - left_end => {
                row.width += NAME_GAP + length;
                row.names.push((line, length));
            }
            _ => rows.push(LegendRow {
                width: length,
                names: vec![(line, length)],
            }),
        }
    }
    let most = (height / LEGEND_SHARE) as i32 / LEGEND_ROW_HEIGHT;
    rows.truncate(most.max(1) as usize);

    // Center Every Row over the Plot Area==========================================================
    let mut top = LEGEND_TOP;
    for row in &rows {
        let mut left = left_end + ((right_end - left_end - row.width) / 2).max(0);
        for (line, length) in &row.names {
            let middle = top + KEY_DROP;
            let half = KEY_THICKNESS / 2;
            let ends = [(left, middle - half), (left + KEY_LENGTH, middle + half)];
            area.draw(&Rectangle::new(ends, line.color.filled()))?;
            area.draw_text(line.name, &font, (left + KEY_LENGTH + KEY_GAP, top))?;
            left += length + NAME_GAP;
        }
        top += LEGEND_ROW_HEIGHT;
    }
    Ok(area.split_vertically(top.max(0) as u32).1)
}

//==================================================================================================
// Function Name: try_get_lines_chart
//   Description: Draw lines over two axes and keep their values.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn try_get_lines_chart(
    spec: LinesSpec<'_>,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> PlotResult<Chart> {
    let size = (style.width, style.height);
    let font_color = style.font_color;

    // Leave Out the Points without a Place on Either Axis==========================================
    let lines: Vec<DrawnLine<'_>> = spec
        .lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let points = line.x.iter().copied().zip(line.y.iter().copied());
            let points = points
                .filter(|&(x, y)| spec.x_scale.has_place(x) && spec.y_scale.has_place(y))
                .collect();
            DrawnLine {
                name: line.name,
                color: get_line_color(line, index, &style),
                points,
            }
        })
        .collect();

    // Find the Axes Padding the Vertical One=======================================================
    let points = || lines.iter().flat_map(|line| &line.points);
    let x_axis = get_x_axis(points().map(|point| point.0), spec.x_scale);
    let y_axis = get_y_axis(points().map(|point| point.1), spec.y_scale, style.noise);
    for axis in [&x_axis, &y_axis] {
        check_range(&axis.range)?;
        check_range(&axis.get_even_range())?;
    }

    // Widen the Label Area When the Labels Are Longer Than Usual===================================
    let y_label_area = get_axis_label_area(&y_axis);

    // Declare a Mutable Buffer to Store the RGB Values for the Image===============================
    let mut rgb_buffer = get_rgb_buffer(size)?;
    let area = {
        let root = PlotBackend::with_buffer(&mut rgb_buffer, size).into_drawing_area();

        // Fill the Background Color================================================================
        root.fill(&style.background_color)?;

        // Draw the Title Centered So Its Top Edge Lands at the Margin==============================
        let mut plot_area = split_off_title(&root, style.title, font_color, VPos::Center)?;

        // Draw the Names of the Lines Which a Single Line Does Not Need============================
        let has_legend = spec.has_legend && lines.len() > 1;
        if has_legend {
            plot_area = draw_legend(&plot_area, &lines, y_label_area, font_color)?;
        }

        // Build the Chart with Its Axes============================================================
        let mut builder = get_chart_builder(&plot_area, y_label_area);
        if has_legend {
            builder.margin_top(LEGEND_GAP);
        }
        let axes = [&x_axis, &y_axis];
        let mut chart = draw_axes(&plot_area, &mut builder, axes, labels, font_color)?;

        // Draw Each Line through Its Points and the Markers over It================================
        let thickness = spec.marker.line_thickness.clamp(0, MAX_MARK_SIZE) * 2;
        let plot_size = chart.plotting_area().dim_in_pixel();
        for line in &lines {
            let points = get_drawn_points(&line.points, axes, plot_size);
            let pixels: Vec<_> = points.iter().map(|p| chart.backend_coord(p)).collect();
            let stroke = line.color.stroke_width(thickness as u32);
            let pieces = split_at_spikes(&points, &pixels, 0.5 * f64::from(thickness));
            chart.draw_series(
                pieces
                    .into_iter()
                    .map(|piece| PathElement::new(piece, stroke)),
            )?;
            draw_marker_series(
                &mut chart,
                line.points.iter().copied(),
                spec.marker.marker_type,
                spec.marker.size,
                line.color,
            )?;
        }
        let area = get_area_shares(chart.plotting_area().get_pixel_range(), size);

        // Present the Chart to the Buffer==========================================================
        root.present()?;
        area
    };

    // Keep the Values behind the Picture===========================================================
    let axes = [x_axis, y_axis];
    let values = lines
        .iter()
        .map(|line| {
            let RGBColor(red, green, blue) = line.color;
            let color = ThemeColor::from_rgb8(red, green, blue);
            LineValues::new(line.name, color, &line.points, &axes)
        })
        .collect();
    Ok(Chart::new(
        get_rgba_handle(&rgb_buffer, size),
        ChartData {
            area,
            aspect: size.0 as f32 / size.1 as f32,
            axes,
            names: [labels.x_label, labels.y_label].map(Name::new),
            content: Content::Lines(values),
        },
    ))
}

//==================================================================================================
// Function Name: get_lines_chart
//   Description: Draw lines with a legend that also show their values under the mouse.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Draws lines that also show their values under the mouse. Show them with
/// [`ChartView`](crate::chart_view::ChartView).
///
/// Give every line a name, so the legend and the values can tell them apart.
pub fn get_lines_chart(
    spec: LinesSpec<'_>,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> Chart {
    try_get_lines_chart(spec, labels, style).unwrap_or_default()
}

//==================================================================================================
// Function Name: get_line_plot_handle
//   Description: Draw one line in the color of the texts or return an empty image if it fails.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Draws a single line in the color of the texts as a picture.
///
/// A plot that cannot be drawn gives an empty image.
pub fn get_line_plot_handle(
    x_values: &[f64],
    y_values: &[f64],
    marker: MarkerStyle,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> Handle {
    let RGBColor(red, green, blue) = style.font_color;
    let line = Line::new("", x_values, y_values).color(ThemeColor::from_rgb8(red, green, blue));
    let spec = LinesSpec {
        lines: &[line],
        marker,
        ..LinesSpec::default()
    };
    get_lines_chart(spec, labels, style).get_handle()
}
