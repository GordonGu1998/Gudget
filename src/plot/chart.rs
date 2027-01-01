//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;
use iced::{Color as ThemeColor, Theme};

// Import Components from the Standard Library======================================================
use std::error::Error;
use std::ops::Range;

// Import Components from the Ndarray Library=======================================================
use ndarray::Array2;

// Import Rayon for Parallel Iteration==============================================================
use rayon::prelude::*;

// Import Components from the Plotters Library======================================================
use plotters::chart::{ChartBuilder, ChartContext};
use plotters::coord::CoordTranslate;
use plotters::coord::Shift;
use plotters::coord::ranged1d::{BoldPoints, Ranged};
use plotters::coord::types::RangedCoordf64;
use plotters::drawing::{DrawingArea, DrawingAreaErrorKind};
use plotters::prelude::{Circle, Cross, DrawingBackend, FontStyle, RGBColor, TriangleMarker};
use plotters::style::text_anchor::{HPos, Pos, VPos};
use plotters::style::{Color, FontDesc, FontFamily, IntoTextStyle};

// Import the Scale between the Sizes of Plotters and Iced Fonts====================================
use super::backend::SIZE_SCALE;

// Import the Text of a Label from the Label Module=================================================
use super::axis::MAX_LABEL_COUNT;
use super::label::format_axis_value;

// Import the Options from the Colormap Module======================================================
use super::colormap::ColorMap;

// Import the Options from the Marker Type Module===================================================
use super::marker::MarkerType;

//==================================================================================================
// State
//==================================================================================================
// Declare the Colors Title and Size Every Chart Is Drawn With======================================
/// The colors, the title and the size of a plot.
#[derive(Debug, Clone, Copy)]
pub struct ChartStyle<'a> {
    // Define the Color behind the Plot=============================================================
    /// The color behind the plot.
    pub background_color: RGBColor,

    // Define the Color of the Texts and the Axes===================================================
    /// The color of the texts and the axes.
    pub font_color: RGBColor,

    // Define the Title=============================================================================
    /// The title. An empty one leaves its space to the plot.
    pub title: &'a str,

    // Define the Width of the Picture in Pixels====================================================
    /// Width of the picture in pixels, from 300 to 16384.
    pub width: u32,

    // Define the Height of the Picture in Pixels===================================================
    /// Height of the picture in pixels, from 300 to 16384.
    pub height: u32,

    // Define the Largest Difference That Is Only Noise of the Program in the Unit Shown============
    /// The largest difference that is only numerical noise, in the unit shown.
    ///
    /// Values that differ by less are drawn as equal. Use 0 to see every difference.
    pub noise: f64,
}

// Declare the Labels of the Two Axes of a Chart====================================================
/// The names of the two axes, with their units.
#[derive(Debug, Clone, Copy)]
pub struct AxisLabels<'a> {
    // Define the Name of the Horizontal Axis=======================================================
    /// The name of the horizontal axis.
    pub x_label: &'a str,

    // Define the Name of the Vertical Axis=========================================================
    /// The name of the vertical axis.
    pub y_label: &'a str,
}

// Declare the Shape the Size and the Line Thickness of the Markers of a Chart======================
/// The look of the points and the lines of a plot.
#[derive(Debug, Clone, Copy)]
pub struct MarkerStyle {
    // Define the Shape of the Markers==============================================================
    /// The shape of the markers.
    pub marker_type: MarkerType,

    // Define Half of the Width of a Marker in Pixels===============================================
    /// Half the width of a marker in pixels. Use 0 for a line without markers.
    pub size: i32,

    // Define the Thickness of a Line===============================================================
    /// Thickness of a line, in steps of two pixels.
    pub line_thickness: i32,
}

// Declare the Plotted Ranges of the Two Axes=======================================================
/// The ranges of the two axes.
#[derive(Debug, Clone)]
pub struct PlotWindow {
    // Define the Range of the Horizontal Axis======================================================
    /// The range of the horizontal axis.
    pub x_range: Range<f64>,

    // Define the Range of the Vertical Axis========================================================
    /// The range of the vertical axis.
    pub y_range: Range<f64>,
}

// Declare the Scale the Color Map and the Value Kept in the Range of a Heatmap=====================
/// The colors of a heatmap.
#[derive(Debug, Clone, Copy)]
pub struct HeatmapSpec {
    // Define the Size of the Unit Shown============================================================
    /// The size of the unit shown. The values are divided by it.
    pub z_factor: f64,

    // Define the Color Map=========================================================================
    /// The color map.
    pub colormap: ColorMap,

    // Define a Value the Color Range Must Contain==================================================
    /// A value the color range must contain, in the unit of the data.
    pub include: Option<f64>,
}

// Declare the Names the Colors and the Highlight of Categories with the Caption of Any Legend======
/// The names and the colors of categories.
#[derive(Debug, Clone, Copy)]
pub struct CategorySpec<'a> {
    // Define the Names=============================================================================
    /// The names, in the order of the category numbers.
    pub names: &'a [String],

    // Define the Color Map of the Colors===========================================================
    /// The color map the colors are taken from.
    pub colormap: ColorMap,

    // Define the Category Which Stands Out=========================================================
    /// The category that keeps its full color while the others fade.
    pub highlight: Option<usize>,

    // Define the Caption of the Legend=============================================================
    /// The caption of the legend, or `None` for no legend.
    pub legend: Option<&'a str>,
}

// Declare the Values That Grade the Color of One Category with the Caption of Any Colorbar=========
/// The values that color one category of a heatmap.
#[derive(Debug, Clone, Copy)]
pub struct GradedSpec<'a> {
    // Define the Values from 0 to 1================================================================
    /// The values from 0 to 1, in a table of the same size as the categories.
    pub values: &'a Array2<f64>,

    // Define the Color Map=========================================================================
    /// The color map.
    pub colormap: ColorMap,

    // Define the Caption of the Colorbar===========================================================
    /// The caption of the colorbar, or `None` for no colorbar.
    pub legend: Option<&'a str>,
}

//==================================================================================================
// Constants
//==================================================================================================
// Define the Margin Shared by Every Chart Title Bottom and Side Layout in This File================
/// Margin around a plot in pixels.
pub const CHART_MARGIN: u32 = 45;

// Define the Gap between the Title Text and the Chart below It Shared by Every Chart===============
/// Gap between the title and the plot in pixels.
pub const TITLE_GAP: u32 = 45;

// Define the Axis Title Size in Pixels Shared by Every Chart=======================================
/// Font size of the names of the axes.
pub const AXIS_TITLE_SIZE: f64 = 35.0;

// Define the Tick Label Size in Pixels Shared by Every Chart=======================================
/// Font size of the numbers on the axes.
pub const TICK_LABEL_SIZE: f64 = 25.0;

// Define the Chart Title Size in Pixels Where the Plot Em Is This over the Ratio===================
/// Font size of the title.
pub const CHART_TITLE_SIZE: f64 = 40.0;

// Define the Axis Label Band Size Shared by Every Chart in This File===============================
/// Space for the numbers and the name of an axis in pixels.
pub const X_LABEL_AREA_SIZE: u32 = 80;

// Define the Characters of a Usual Label and the Width in Pixels of Each One beyond Them===========
const USUAL_LABEL_LENGTH: usize = 5;
const LABEL_DIGIT_WIDTH: u32 = 14;

// Define the Pixel Sizes of the Colorbar Margins Bar Width Caption Height and the Caption Gap======
/// Margin on the left of a colorbar in pixels.
pub const COLORBAR_MARGIN_LEFT: u32 = 15;
// Define the Margin on the Right of a Colorbar in Pixels-------------------------------------------
/// Margin on the right of a colorbar in pixels.
pub const COLORBAR_MARGIN_RIGHT: u32 = 20;
// Define the Width of a Colorbar in Pixels---------------------------------------------------------
/// Width of a colorbar in pixels.
pub const COLORBAR_BAR_WIDTH: u32 = 40;
// Define the Height of the Caption of a Colorbar in Pixels-----------------------------------------
/// Height of the caption of a colorbar in pixels.
pub const COLORBAR_CAPTION_SIZE: u32 = 35;
// Define the Gap between the Numbers and the Caption of a Colorbar in Pixels-----------------------
/// Gap between the numbers and the caption of a colorbar in pixels.
pub const COLORBAR_CAPTION_GAP: u32 = 15;

// Define the Smallest and the Largest Side of a Plot in Pixels=====================================
const SIDE_RANGE: (u32, u32) = (300, 16384);

// Define the Narrowest Range of an Axis as a Share of Its Largest Value============================
const MIN_SPAN_SHARE: f64 = 1.0e-9;

// Define the Smallest Gap between Two Labels of an Axis in Pixels==================================
const LABEL_GAP: u32 = 3;

// Define the Largest Marker and the Thickest Line in Pixels========================================
pub(crate) const MAX_MARK_SIZE: i32 = 1000;

//==================================================================================================
// Errors
//==================================================================================================
// Declare the Error of a Plot That Could Not Be Drawn==============================================
/// The error of a plot that could not be drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlotError;

// Declare the Result of Drawing a Part of a Plot===================================================
/// The result of drawing a part of a plot.
pub type PlotResult<T> = Result<T, PlotError>;

// Define the Conversion from the Error of the Drawing Backend======================================
impl<E: Error + Send + Sync> From<DrawingAreaErrorKind<E>> for PlotError {
    //==============================================================================================
    // Function Name: from
    //   Description: Drop the detail of the backend error as a plot either succeeds or fails.
    //     Edit Date: Oct 22nd, 2026.
    //==============================================================================================
    fn from(_: DrawingAreaErrorKind<E>) -> Self {
        Self
    }
}

//==================================================================================================
// Implementation
//==================================================================================================
impl<'a> ChartStyle<'a> {
    //==============================================================================================
    // Function Name: new
    //   Description: Get the style of a square chart in the colors of the cards of a theme.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// A square plot with the colors of a card. `side` is its size in pixels.
    pub fn new(theme: &Theme, title: &'a str, side: u32) -> Self {
        Self {
            background_color: get_rgb_color(theme.extended_palette().background.weakest.color),
            font_color: get_rgb_color(theme.palette().text),
            title,
            width: side,
            height: side,
            noise: 0.0,
        }
    }
}

//==================================================================================================
// Function Name: get_plot_font
//   Description: Build the font of a text of a plot in the typeface of the application.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// The font of a plot in a size, for the drawing functions of plotters.
pub fn get_plot_font(size: f64, style: FontStyle) -> FontDesc<'static> {
    FontDesc::new(FontFamily::SansSerif, size * SIZE_SCALE, style)
}

//==================================================================================================
// Function Name: empty_handle
//   Description: Build a trivial fully transparent placeholder image handle with no render cost.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// A transparent image of one pixel, to show before the first plot is drawn.
pub fn empty_handle() -> Handle {
    Handle::from_rgba(1, 1, vec![0, 0, 0, 0])
}

//==================================================================================================
// Function Name: get_rgba_handle
//   Description: Turn an RGB buffer into an image handle with every pixel opaque.
//     Edit Date: Nov 23rd, 2026.
//==================================================================================================
/// Turns a buffer with three bytes per pixel into an image.
pub fn get_rgba_handle(rgb_buffer: &[u8], (width, height): (u32, u32)) -> Handle {
    let rgba_buffer: Vec<u8> = rgb_buffer
        .par_chunks_exact(3)
        .flat_map_iter(|rgb| [rgb[0], rgb[1], rgb[2], 255])
        .collect();
    Handle::from_rgba(width, height, rgba_buffer)
}

//==================================================================================================
// Function Name: draw_marker_series
//   Description: Draw one marker of the chosen type at every given point of a chart.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Draws a marker at every point of a chart.
pub fn draw_marker_series<DB, CT>(
    chart: &mut ChartContext<'_, DB, CT>,
    points: impl IntoIterator<Item = (f64, f64)>,
    marker_type: MarkerType,
    marker_size: i32,
    color: RGBColor,
) -> PlotResult<()>
where
    DB: DrawingBackend,
    CT: CoordTranslate<From = (f64, f64)>,
{
    // Keep the Size within What a Plot Can Hold====================================================
    let marker_size = marker_size.clamp(0, MAX_MARK_SIZE);

    // Match outside the Draw Series Call to Bypass the Plotters Type Requirements==================
    match marker_type {
        MarkerType::Circle => chart.draw_series(
            points
                .into_iter()
                .map(|point| Circle::new(point, marker_size, color.filled())),
        )?,
        MarkerType::Cross => chart.draw_series(
            points
                .into_iter()
                .map(|point| Cross::new(point, marker_size, color.stroke_width(2))),
        )?,
        MarkerType::Triangle => chart.draw_series(
            points
                .into_iter()
                .map(|point| TriangleMarker::new(point, marker_size, color.filled())),
        )?,
    };
    Ok(())
}

//==================================================================================================
// Function Name: crop_to_square
//   Description: Crop a drawing area to its largest centered square.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// The largest square in the middle of an area.
pub fn crop_to_square<DB: DrawingBackend>(area: DrawingArea<DB, Shift>) -> DrawingArea<DB, Shift> {
    let (area_width, area_height) = area.dim_in_pixel();
    let square_side = area_width.min(area_height);
    let extra_width = area_width - square_side;
    let extra_height = area_height - square_side;

    area.margin(
        (extra_height / 2) as i32,
        (extra_height / 2) as i32,
        (extra_width / 2) as i32,
        (extra_width / 2) as i32,
    )
}

//==================================================================================================
// Function Name: split_off_title
//   Description: Draw the title of a chart at the top and give the area below it.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Draws the title and returns the area below it.
pub fn split_off_title<DB: DrawingBackend>(
    root: &DrawingArea<DB, Shift>,
    title: &str,
    font_color: RGBColor,
    anchor: VPos,
) -> PlotResult<DrawingArea<DB, Shift>> {
    // Give the Title No Space When There Is None===================================================
    if title.is_empty() {
        return Ok(root.clone());
    }

    // Define the Title Font and Style==============================================================
    let font = get_plot_font(CHART_TITLE_SIZE, FontStyle::Bold)
        .color(&font_color)
        .pos(Pos::new(HPos::Center, anchor));

    // Estimate the Text Size and Split the Root Area to Allocate Space for the Title===============
    let text_size = root.estimate_text_size(title, &font).unwrap_or((300, 48));
    let (width, _) = root.dim_in_pixel();
    let (title_area, bottom_area) = root.split_vertically(CHART_MARGIN + text_size.1);

    // Draw the Title Centered So Its Top Edge Lands at the Margin Matching the Bottom Gap==========
    title_area.draw_text(
        title,
        &font,
        (
            width as i32 / 2,
            CHART_MARGIN as i32 + text_size.1 as i32 / 2,
        ),
    )?;
    Ok(bottom_area)
}

//==================================================================================================
// Function Name: get_y_label_area
//   Description: Get the width of the vertical label area which grows when an end label is long.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Width for the numbers and the name of the vertical axis, given the texts at its two ends.
pub fn get_y_label_area(low_label: &str, high_label: &str) -> u32 {
    let label_length = low_label.chars().count().max(high_label.chars().count());
    let extra_length = label_length.saturating_sub(USUAL_LABEL_LENGTH) as u32;
    X_LABEL_AREA_SIZE + 20 + extra_length * LABEL_DIGIT_WIDTH
}

//==================================================================================================
// Function Name: get_heatmap_label_area
//   Description: Get the width of the vertical label area of a heatmap by its longest label.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn get_heatmap_label_area(range: &Range<f64>) -> u32 {
    let longest = RangedCoordf64::from(range.clone())
        .key_points(BoldPoints(MAX_LABEL_COUNT))
        .into_iter()
        .map(|value| format_axis_value(value, range))
        .max_by_key(String::len)
        .unwrap_or_default();
    if longest.len() > USUAL_LABEL_LENGTH {
        get_y_label_area(&longest, &longest)
    } else {
        X_LABEL_AREA_SIZE
    }
}

//==================================================================================================
// Function Name: get_chart_builder
//   Description: Get the chart builder with the margins that make the plot area square.
//     Edit Date: Nov 20th, 2026.
//==================================================================================================
/// A chart builder with the margins that keep the plot area of a square picture square.
pub fn get_chart_builder<'a, DB: DrawingBackend>(
    area: &'a DrawingArea<DB, Shift>,
    y_label_area_size: u32,
) -> ChartBuilder<'a, 'a, DB> {
    // Derive the Side Margins So Both Directions Lose the Same Length==============================
    let side_margin = (TITLE_GAP + CHART_MARGIN) / 2;
    let mut builder = ChartBuilder::on(area);
    builder
        .margin_top(TITLE_GAP)
        .margin_bottom(CHART_MARGIN)
        .margin_left(side_margin)
        .margin_right(side_margin)
        .x_label_area_size(X_LABEL_AREA_SIZE)
        .y_label_area_size(y_label_area_size);
    builder
}

//==================================================================================================
// Function Name: get_x_label_count
//   Description: Get the most labels of the horizontal axis that stand side by side.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn get_x_label_count<DB: DrawingBackend>(
    area: &DrawingArea<DB, Shift>,
    y_label_area_size: u32,
    range: &Range<f64>,
    get_text: impl Fn(f64) -> String,
) -> usize {
    let (width, _) = area.dim_in_pixel();
    let length = width.saturating_sub(TITLE_GAP + CHART_MARGIN + y_label_area_size);
    let span = (range.end - range.start).abs();
    let font = get_plot_font(TICK_LABEL_SIZE, FontStyle::Normal).into_text_style(area);
    let axis = RangedCoordf64::from(range.clone());
    (2..=MAX_LABEL_COUNT)
        .rev()
        .find(|&count| {
            let ticks = axis.key_points(BoldPoints(count));
            let &[first, second, ..] = &ticks[..] else {
                return true;
            };
            let widest = ticks
                .iter()
                .filter_map(|&tick| area.estimate_text_size(&get_text(tick), &font).ok())
                .map(|(width, _)| width)
                .max()
                .unwrap_or(0);
            let step = (second - first).abs() / span * f64::from(length);
            f64::from(widest + LABEL_GAP) <= step
        })
        .unwrap_or(2)
}

//==================================================================================================
// Function Name: get_rgb_color
//   Description: Turn a color of the theme into a color of the plots.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn get_rgb_color(color: ThemeColor) -> RGBColor {
    let [red, green, blue] = [color.r, color.g, color.b].map(|part| (part * 255.0).round() as u8);
    RGBColor(red, green, blue)
}

//==================================================================================================
// Function Name: get_rgb_buffer
//   Description: Get the buffer of a plot or an error for a side that cannot hold one.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// An empty buffer for a picture with three bytes per pixel.
///
/// A side below 300 or above 16384 pixels gives an error.
pub fn get_rgb_buffer((width, height): (u32, u32)) -> PlotResult<Vec<u8>> {
    let is_fit = |side: u32| (SIDE_RANGE.0..=SIDE_RANGE.1).contains(&side);
    if is_fit(width) && is_fit(height) {
        Ok(vec![0; width as usize * height as usize * 3])
    } else {
        Err(PlotError)
    }
}

//==================================================================================================
// Function Name: check_range
//   Description: Return an error for a range whose ends are not finite or fall together.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Returns an error for a range that is not finite or has no length.
pub fn check_range(range: &Range<f64>) -> PlotResult<()> {
    let span = (range.end - range.start).abs();
    let largest = range.start.abs().max(range.end.abs());
    if span.is_finite() && span > MIN_SPAN_SHARE * largest {
        Ok(())
    } else {
        Err(PlotError)
    }
}

//==================================================================================================
// Function Name: get_area_shares
//   Description: Get the edges of the plot area as shares of the picture.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn get_area_shares(
    (columns, rows): (Range<i32>, Range<i32>),
    (width, height): (u32, u32),
) -> [f32; 4] {
    [
        columns.start as f32 / width as f32,
        rows.start as f32 / height as f32,
        columns.end as f32 / width as f32,
        rows.end as f32 / height as f32,
    ]
}
