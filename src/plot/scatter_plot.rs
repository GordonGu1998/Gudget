//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;

// Import Components from the Plotters Library======================================================
use plotters::drawing::IntoDrawingArea;
use plotters::prelude::{Circle, FontStyle, PathElement, RGBColor, Text};
use plotters::style::Color;
use plotters::style::text_anchor::{HPos, Pos, VPos};

// Import the Logarithmic Axis with Its Labels======================================================
use super::axes::{draw_axes, get_axis_label_area};
use super::axis::{Axis, Scale, get_power_text};

// Import the Bitmap Backend That Draws the Text with the Corrected Glyph Placement=================
use super::backend::PlotBackend;

// Import the Shared Types Constants and Helpers from the Chart Module==============================
use super::chart::{
    AxisLabels, ChartStyle, PlotError, PlotResult, check_range, empty_handle, get_chart_builder,
    get_plot_font, get_rgb_buffer, get_rgba_handle, split_off_title,
};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Smallest Power of Ten Written with Decimals===========================================
const SMALLEST_POWER: i32 = -3;

// Define the Fewest Decades of an Axis before the Space around the Points==========================
const MIN_DECADES: f64 = 0.5;

//==================================================================================================
// State
//==================================================================================================
// Declare a Point of the Chart with Its Name Color and Radius in Pixels============================
/// One point of a scatter plot.
#[derive(Debug, Clone, Copy)]
pub struct ScatterPoint<'a> {
    // Define the X Value===========================================================================
    /// The X value, which must be above zero.
    pub x: f64,

    // Define the Y Value===========================================================================
    /// The Y value, which must be above zero.
    pub y: f64,

    // Define the Name Written beside the Point=====================================================
    /// The name written beside the point.
    pub label: &'a str,

    // Define the Color=============================================================================
    /// The color, as red, green and blue.
    pub color: [u8; 3],

    // Define the Radius in Pixels==================================================================
    /// Radius in pixels.
    pub radius: u32,

    // Define Whether the Point Stands Out with an Outline and a Bold Name==========================
    /// Whether the point stands out with an outline and a bold name.
    pub is_chosen: bool,
}

// Declare the Points and the Name of Their Ratio Whose Lines Are Drawn=============================
/// The points of a scatter plot.
#[derive(Debug, Clone, Copy)]
pub struct ScatterPlotData<'a> {
    // Define the Points============================================================================
    /// The points.
    pub points: &'a [ScatterPoint<'a>],

    // Define the Symbol of the Ratio of Y to X=====================================================
    /// The symbol of the ratio Y/X. With one, lines of constant ratio are drawn and labeled.
    pub ratio_symbol: Option<&'a str>,
}

//==================================================================================================
// Function Name: get_log_axis
//   Description: Get a logarithmic axis with some space around positive values.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_log_axis(values: impl Iterator<Item = f64>) -> Axis {
    let (low, high) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
        (low.min(value.log10()), high.max(value.log10()))
    });
    let range = if low > high {
        1.0..10.0
    } else {
        let span = (high - low).max(MIN_DECADES);
        let middle = 0.5 * (low + high);
        let half = 0.5 * span * (1.0 + 2.0 / 7.0);
        10.0_f64.powf(middle - half)..10.0_f64.powf(middle + half)
    };
    Axis {
        range,
        scale: Scale::Logarithmic,
    }
}

//==================================================================================================
// Function Name: get_ratio_text
//   Description: Write a multiple of a power of ten without trailing zeros.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_ratio_text(multiple: f64, power: i32) -> String {
    match (power, multiple == 1.0) {
        (SMALLEST_POWER.., _) => {
            let text = format!("{:.3}", multiple * 10.0_f64.powi(power));
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        }
        (_, true) => get_power_text(power),
        (_, false) => format!("{multiple:.0}·{}", get_power_text(power)),
    }
}

// Declare a Box of the Image in Pixels from Its Upper Left Corner to Its Lower Right One===========
#[derive(Debug, Clone, Copy)]
struct Box2D {
    // Define the Corner at the Upper Left==========================================================
    low: (i32, i32),

    // Define the Corner at the Lower Right=========================================================
    high: (i32, i32),
}

impl Box2D {
    //==============================================================================================
    // Function Name: contains
    //   Description: Tell whether another box lies wholly inside this one.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn contains(&self, other: &Box2D) -> bool {
        other.low.0 >= self.low.0
            && other.low.1 >= self.low.1
            && other.high.0 <= self.high.0
            && other.high.1 <= self.high.1
    }

    //==============================================================================================
    // Function Name: overlaps
    //   Description: Tell whether another box shares any area with this one.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn overlaps(&self, other: &Box2D) -> bool {
        self.low.0 < other.high.0
            && other.low.0 < self.high.0
            && self.low.1 < other.high.1
            && other.low.1 < self.high.1
    }
}

// Declare the Name Place of a Dot and How Its Text Hangs from the Point============================
#[derive(Clone, Copy)]
struct LabelPlace {
    // Define the Area the Label Covers=============================================================
    area: Box2D,

    // Define the Point the Label Is Drawn From=====================================================
    anchor: (i32, i32),

    // Define the Side of the Label at the Point====================================================
    horizontal: HPos,

    // Define the Height of the Label at the Point==================================================
    vertical: VPos,
}

//==================================================================================================
// Function Name: get_label_places
//   Description: Get the places to try for the name of a dot best first.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
fn get_label_places(center: (i32, i32), radius: i32, size: (i32, i32)) -> Vec<LabelPlace> {
    let (width, height) = size;
    let (cx, cy) = center;
    let gap = radius + 8;
    let place = |anchor: (i32, i32), horizontal: HPos, vertical: VPos| {
        let x0 = match horizontal {
            HPos::Left => anchor.0,
            HPos::Center => anchor.0 - width / 2,
            HPos::Right => anchor.0 - width,
        };
        let y0 = match vertical {
            VPos::Top => anchor.1,
            VPos::Center => anchor.1 - height / 2,
            VPos::Bottom => anchor.1 - height,
        };
        LabelPlace {
            area: Box2D {
                low: (x0, y0),
                high: (x0 + width, y0 + height),
            },
            anchor,
            horizontal,
            vertical,
        }
    };
    let mut places = vec![
        place((cx + gap, cy), HPos::Left, VPos::Center),
        place((cx - gap, cy), HPos::Right, VPos::Center),
        place((cx, cy - gap), HPos::Center, VPos::Bottom),
        place((cx, cy + gap), HPos::Center, VPos::Top),
        place((cx + gap, cy - gap), HPos::Left, VPos::Bottom),
        place((cx + gap, cy + gap), HPos::Left, VPos::Top),
        place((cx - gap, cy - gap), HPos::Right, VPos::Bottom),
        place((cx - gap, cy + gap), HPos::Right, VPos::Top),
    ];
    for lines in 1..=4 {
        let shift = lines * height;
        places.extend([
            place((cx + gap, cy - shift), HPos::Left, VPos::Center),
            place((cx + gap, cy + shift), HPos::Left, VPos::Center),
            place((cx - gap, cy - shift), HPos::Right, VPos::Center),
            place((cx - gap, cy + shift), HPos::Right, VPos::Center),
            place((cx, cy - gap - shift), HPos::Center, VPos::Bottom),
            place((cx, cy + gap + shift), HPos::Center, VPos::Top),
        ]);
    }
    places
}

//==================================================================================================
// Function Name: try_get_scatter_plot_handle
//   Description: Generate the image of named dots on log axes.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn try_get_scatter_plot_handle(
    data: ScatterPlotData<'_>,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> PlotResult<Handle> {
    let ChartStyle {
        background_color,
        font_color,
        title,
        width: img_width,
        height: img_height,
        ..
    } = style;

    // Find the Ranges of the Two Axes around the Points That Can Be Drawn==========================
    let points: Vec<&ScatterPoint<'_>> = data
        .points
        .iter()
        .filter(|point| [point.x, point.y].iter().all(|v| v.is_finite() && *v > 0.0))
        .collect();
    let x_axis = get_log_axis(points.iter().map(|point| point.x));
    let y_axis = get_log_axis(points.iter().map(|point| point.y));
    let [x_range, y_range] = [&x_axis.range, &y_axis.range];
    check_range(x_range)?;
    check_range(y_range)?;
    if !(x_range.start.is_normal() && y_range.start.is_normal()) {
        return Err(PlotError);
    }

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

        // Build the Chart with a Logarithmic Axis on Both Sides====================================
        let mut builder = get_chart_builder(&plot_area, get_axis_label_area(&y_axis));
        let axes = [&x_axis, &y_axis];
        let mut chart = draw_axes(&plot_area, &mut builder, axes, labels, font_color)?;
        let bottom_left = chart.backend_coord(&(x_range.start, y_range.start));
        let top_right = chart.backend_coord(&(x_range.end, y_range.end));

        // Draw the Lines of Constant Ratio at 1 and 3 Times Each Power of Ten======================
        if let Some(symbol) = data.ratio_symbol {
            let line_font = get_plot_font(22.0, FontStyle::Normal).color(&font_color.mix(0.7));
            let first = (y_range.start / x_range.end).log10().floor() as i32;
            let last = (y_range.end / x_range.start).log10().ceil() as i32;
            for (power, multiple) in
                (first..=last).flat_map(|power| [1.0, 3.0].map(|multiple| (power, multiple)))
            {
                let ratio = multiple * 10.0_f64.powi(power);
                let x_low = x_range.start.max(y_range.start / ratio);
                let x_high = x_range.end.min(y_range.end / ratio);
                if x_low >= x_high {
                    continue;
                }
                chart.draw_series(std::iter::once(PathElement::new(
                    [(x_low, ratio * x_low), (x_high, ratio * x_high)],
                    font_color.mix(0.4).stroke_width(2),
                )))?;

                // Write the Value inside the Chart at the End of the Line==========================
                let is_at_top = ratio * x_high >= y_range.end * 0.999;
                let (side, edge) = if is_at_top {
                    (HPos::Left, VPos::Top)
                } else {
                    (HPos::Right, VPos::Bottom)
                };
                chart.draw_series(std::iter::once(Text::new(
                    format!("{symbol} = {}", get_ratio_text(multiple, power)),
                    (x_high, ratio * x_high),
                    line_font.clone().pos(Pos::new(side, edge)),
                )))?;
            }
        }

        // Draw the Dots Chosen Ones with an Outline around Them====================================
        for point in &points {
            let color = RGBColor(point.color[0], point.color[1], point.color[2]);
            chart.draw_series(std::iter::once(Circle::new(
                (point.x, point.y),
                point.radius,
                color.filled(),
            )))?;
            if point.is_chosen {
                chart.draw_series(std::iter::once(Circle::new(
                    (point.x, point.y),
                    point.radius,
                    font_color.stroke_width(3),
                )))?;
            }
        }

        // Write Each Chosen Name First at an Overlap Free Place around Its Dot inside the Chart====
        let bounds = Box2D {
            low: (bottom_left.0, top_right.1),
            high: (top_right.0, bottom_left.1),
        };
        let centers: Vec<(i32, i32)> = points
            .iter()
            .map(|point| chart.backend_coord(&(point.x, point.y)))
            .collect();
        let mut taken: Vec<Box2D> = points
            .iter()
            .zip(&centers)
            .map(|(point, center)| {
                let radius = point.radius as i32;
                Box2D {
                    low: (center.0 - radius, center.1 - radius),
                    high: (center.0 + radius, center.1 + radius),
                }
            })
            .collect();
        let mut order: Vec<usize> = (0..points.len()).collect();
        order.sort_by_key(|&index| !points[index].is_chosen);
        for index in order {
            let point = points[index];
            let weight = if point.is_chosen {
                FontStyle::Bold
            } else {
                FontStyle::Normal
            };
            let font = get_plot_font(26.0, weight).color(&font_color);
            let (width, height) = root
                .estimate_text_size(point.label, &font)
                .map_or((200, 30), |(w, h)| (w as i32, h as i32));
            let places = get_label_places(centers[index], point.radius as i32, (width, height));
            let best = places
                .iter()
                .find(|place| {
                    bounds.contains(&place.area)
                        && !taken.iter().any(|box_| box_.overlaps(&place.area))
                })
                .or_else(|| places.iter().find(|place| bounds.contains(&place.area)))
                .unwrap_or(&places[0]);
            taken.push(best.area);
            root.draw_text(
                point.label,
                &font.pos(Pos::new(best.horizontal, best.vertical)),
                best.anchor,
            )?;
        }

        // Present the Chart to the Buffer==========================================================
        root.present()?;
    }

    // Return the Iced Image Handle=================================================================
    Ok(get_rgba_handle(&rgb_buffer, (img_width, img_height)))
}

//==================================================================================================
// Function Name: get_scatter_plot_handle
//   Description: Draw the plot or return an empty image if the drawing fails.
//     Edit Date: Oct 22nd, 2026.
//==================================================================================================
/// Draws points on two logarithmic axes as a picture.
///
/// The names find places where they do not cover each other. A plot that cannot be drawn gives an
/// empty image.
pub fn get_scatter_plot_handle(
    data: ScatterPlotData<'_>,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> Handle {
    try_get_scatter_plot_handle(data, labels, style).unwrap_or_else(|_| empty_handle())
}
