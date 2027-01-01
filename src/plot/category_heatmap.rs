//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;

// Import Components from the Rayon Library=========================================================
use rayon::prelude::*;

// Import Components from the Ndarray Library=======================================================
use ndarray::Array2;

// Import Components from the Plotters Library======================================================
use plotters::coord::Shift;
use plotters::drawing::DrawingArea;
use plotters::prelude::{ChartBuilder, DrawingBackend, FontStyle, RGBColor, Rectangle, Text};
use plotters::style::Color;
use plotters::style::text_anchor::{HPos, Pos, VPos};

// Import the Scale of the Colors from the Label Module=============================================
use super::label::ColorScale;

// Import the Shared Types Constants and Helpers from the Chart Module==============================
use super::chart::{
    AXIS_TITLE_SIZE, AxisLabels, COLORBAR_CAPTION_GAP, COLORBAR_CAPTION_SIZE, COLORBAR_MARGIN_LEFT,
    COLORBAR_MARGIN_RIGHT, CategorySpec, ChartStyle, GradedSpec, PlotError, PlotResult, PlotWindow,
    TICK_LABEL_SIZE, X_LABEL_AREA_SIZE, empty_handle, get_plot_font,
};

// Import the Colorbar with Its Value Axis and the Drawing of the Cells beside a Panel==============
use super::cell_heatmap::{SidePanel, get_cell_heatmap_handle};
use super::colorbar_spec::{ColorbarRange, ColorbarSpec};

// Import the Colormap Sampled for the Categories===================================================
use super::colormap::ColorMap;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Share of a Category Color Kept When Another Category Is Highlighted===================
const DIMMED_SHARE: f64 = 0.15;

//==================================================================================================
// Function Name: get_category_colors
//   Description: Sample the colormap at equal steps from the first to the last category.
//     Edit Date: Oct 26th, 2026.
//==================================================================================================
/// The colors of a number of categories, taken from the color map at equal steps.
pub fn get_category_colors(num_category: usize, colormap: ColorMap) -> Vec<RGBColor> {
    (0..num_category)
        .map(|i| {
            let norm = if num_category > 1 {
                i as f64 / (num_category - 1) as f64
            } else {
                0.5
            };
            let [red, green, blue] = colormap.get_rgb(norm);
            RGBColor(red, green, blue)
        })
        .collect()
}

//==================================================================================================
// Function Name: get_dimmed_color
//   Description: Fade a category color toward the background when another one is highlighted.
//     Edit Date: Oct 22nd, 2026.
//==================================================================================================
fn get_dimmed_color(color: RGBColor, background: RGBColor) -> RGBColor {
    let blend = |c: u8, b: u8| (DIMMED_SHARE * c as f64 + (1.0 - DIMMED_SHARE) * b as f64) as u8;
    RGBColor(
        blend(color.0, background.0),
        blend(color.1, background.1),
        blend(color.2, background.2),
    )
}

//==================================================================================================
// State
//==================================================================================================
// Declare the Legend of a Discrete Field with One Block per Category beside the Heatmap============
struct CategoryLegend<'a> {
    // Define the Color of Every Category and the Names with Their Caption==========================
    colors: Vec<RGBColor>,

    // Define the Names and Colors to Show==========================================================
    spec: CategorySpec<'a>,

    // Define the Color of the Texts================================================================
    font_color: RGBColor,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl SidePanel for CategoryLegend<'_> {
    //==============================================================================================
    // Function Name: get_label_width
    //   Description: Get the width of the label area from the widest name and the caption.
    //     Edit Date: Nov 23rd, 2026.
    //==============================================================================================
    fn get_label_width<DB: DrawingBackend>(&self, root: &DrawingArea<DB, Shift>) -> u32 {
        let label_font = get_plot_font(TICK_LABEL_SIZE, FontStyle::Normal).color(&self.font_color);
        let widest_name = self
            .spec
            .names
            .iter()
            .map(|name| {
                root.estimate_text_size(&format!(" {name} "), &label_font)
                    .map_or(0, |size| size.0)
            })
            .max()
            .unwrap_or(0);
        widest_name + COLORBAR_CAPTION_SIZE + COLORBAR_CAPTION_GAP
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw one block of equal height per category with its name beside the block.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw<DB: DrawingBackend>(
        &self,
        area: &DrawingArea<DB, Shift>,
        margins: (u32, u32),
        label_width: u32,
    ) -> PlotResult<()> {
        let Self {
            colors,
            spec,
            font_color,
        } = self;
        let num_category = colors.len() as f64;

        // Build the Legend Chart without Ticks=====================================================
        let mut legend = ChartBuilder::on(area)
            .margin_top(margins.0 as i32)
            .margin_bottom(margins.1 as i32)
            .margin_left(COLORBAR_MARGIN_LEFT)
            .margin_right(COLORBAR_MARGIN_RIGHT)
            .x_label_area_size(X_LABEL_AREA_SIZE)
            .right_y_label_area_size(label_width)
            .build_cartesian_2d(
                0.0f64..1.0f64,
                ColorbarRange {
                    axis: (0.0..num_category).into(),
                    ticks: Vec::new(),
                },
            )?;

        // Configure and Draw the Legend Mesh=======================================================
        legend
            .configure_mesh()
            .disable_x_mesh()
            .disable_x_axis()
            .disable_y_mesh()
            .y_desc(spec.legend.unwrap_or_default())
            .axis_desc_style(get_plot_font(AXIS_TITLE_SIZE, FontStyle::Normal).color(font_color))
            .axis_style(*font_color)
            .draw()?;

        // Draw the Blocks with the First Category at the Bottom====================================
        legend.draw_series(colors.iter().enumerate().map(|(i, &color)| {
            Rectangle::new([(0.0, i as f64), (1.0, i as f64 + 1.0)], color.filled())
        }))?;

        // Draw Every Name Left Aligned at the Center of Its Block==================================
        let (area_width, area_height) = area.dim_in_pixel();
        let bar_right = (area_width - COLORBAR_MARGIN_RIGHT - label_width) as i32;
        let bar_top = margins.0 as i32;
        let bar_height = area_height as i32 - (margins.0 + margins.1 + X_LABEL_AREA_SIZE) as i32;
        let name_font = get_plot_font(TICK_LABEL_SIZE, FontStyle::Normal)
            .color(font_color)
            .pos(Pos::new(HPos::Left, VPos::Center));
        for (i, name) in spec.names.iter().enumerate() {
            let y = bar_top as f64
                + ((colors.len() - i) as f64 - 0.5) / num_category * bar_height as f64;
            area.draw(&Text::new(
                format!(" {name} "),
                (bar_right, y as i32),
                &name_font,
            ))?;
        }
        Ok(())
    }
}

//==================================================================================================
// Function Name: try_get_category_heatmap_handle
//   Description: Generate a heatmap image handle of a discrete field with a stepped legend.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn try_get_category_heatmap_handle(
    data: &Array2<f64>,
    spec: CategorySpec<'_>,
    window: PlotWindow,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> PlotResult<Handle> {
    // Bring the Values into the Order of the Cells Whatever Slice or Turned Table They Come from===
    let data = data.as_standard_layout();
    let data_slice = data.as_slice().ok_or(PlotError)?;
    if spec.names.is_empty() {
        return Err(PlotError);
    }

    // Fade Every Category but the Highlighted One==================================================
    let colors: Vec<RGBColor> = get_category_colors(spec.names.len(), spec.colormap)
        .into_iter()
        .enumerate()
        .map(|(i, color)| match spec.highlight {
            Some(chosen) if chosen != i => get_dimmed_color(color, style.background_color),
            _ => color,
        })
        .collect();

    // Color Every Cell in Parallel and Leave a Cell without a Value without a Color================
    let cell_colors: Vec<[u8; 4]> = data_slice
        .par_iter()
        .map(|&val| {
            if !val.is_finite() {
                return [0; 4];
            }
            let color = colors[(val as usize).min(colors.len() - 1)];
            [color.0, color.1, color.2, 255]
        })
        .collect();

    // Draw the Cells beside the Legend=============================================================
    let legend = spec.legend.map(|_| CategoryLegend {
        colors,
        spec,
        font_color: style.font_color,
    });
    get_cell_heatmap_handle(
        &cell_colors,
        data.dim(),
        window,
        labels,
        style,
        legend.as_ref(),
    )
    .map(|(handle, _)| handle)
}

//==================================================================================================
// Function Name: get_category_heatmap_handle
//   Description: Draw the plot or return an empty image if the drawing fails.
//     Edit Date: Oct 22nd, 2026.
//==================================================================================================
/// A heatmap whose cells hold the numbers of categories, counted from 0.
///
/// The first index of `data` runs along X. A cell that is not finite stays empty. A plot that
/// cannot be drawn gives an empty image.
pub fn get_category_heatmap_handle(
    data: &Array2<f64>,
    spec: CategorySpec<'_>,
    window: PlotWindow,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> Handle {
    try_get_category_heatmap_handle(data, spec, window, labels, style)
        .unwrap_or_else(|_| empty_handle())
}

//==================================================================================================
// Function Name: try_get_graded_heatmap_handle
//   Description: Color one category by its values from zero to one and gray out the others.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn try_get_graded_heatmap_handle(
    data: &Array2<f64>,
    spec: GradedSpec<'_>,
    window: PlotWindow,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> PlotResult<Handle> {
    // Bring the Values into the Order of the Cells Whatever Slice or Turned Table They Come from===
    let data = data.as_standard_layout();
    let class_slice = data.as_slice().ok_or(PlotError)?;
    if data.dim() != spec.values.dim() {
        return Err(PlotError);
    }
    let values = spec.values.as_standard_layout();
    let value_slice = values.as_slice().ok_or(PlotError)?;

    // Take a Neutral Gray between the Background and the Texts for the Other Categories============
    let gray = get_dimmed_color(style.font_color, style.background_color);

    // Color Every Cell in Parallel and Leave a Cell without a Value without a Color================
    let cell_colors: Vec<[u8; 4]> = class_slice
        .par_iter()
        .zip(value_slice)
        .map(|(class, &value)| {
            if value.is_finite() {
                let [red, green, blue] = spec.colormap.get_rgb(value.clamp(0.0, 1.0));
                [red, green, blue, 255]
            } else if class.is_finite() {
                [gray.0, gray.1, gray.2, 255]
            } else {
                [0; 4]
            }
        })
        .collect();

    // Draw the Cells beside a Colorbar of the Same Range for Every Result==========================
    let colorbar = spec.legend.map(|caption| {
        ColorbarSpec::new(
            ColorScale::new(0.0, 1.0, 0.0),
            caption,
            (spec.colormap, style.font_color),
        )
    });
    get_cell_heatmap_handle(
        &cell_colors,
        data.dim(),
        window,
        labels,
        style,
        colorbar.as_ref(),
    )
    .map(|(handle, _)| handle)
}

//==================================================================================================
// Function Name: get_graded_heatmap_handle
//   Description: Draw the plot or return an empty image if the drawing fails.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
/// A heatmap that colors one category by its values and shows the others in gray.
///
/// A cell takes a color where `spec.values` is finite and gray where only `data` is. A plot that
/// cannot be drawn gives an empty image.
pub fn get_graded_heatmap_handle(
    data: &Array2<f64>,
    spec: GradedSpec<'_>,
    window: PlotWindow,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
) -> Handle {
    try_get_graded_heatmap_handle(data, spec, window, labels, style)
        .unwrap_or_else(|_| empty_handle())
}
