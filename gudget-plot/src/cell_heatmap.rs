//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;

// Import Components from the Plotters Library======================================================
use plotters::coord::Shift;
use plotters::drawing::{DrawingArea, IntoDrawingArea};
use plotters::prelude::{DrawingBackend, FontStyle};
use plotters::style::Color;
use plotters::style::text_anchor::VPos;

// Import the Bitmap Backend That Draws the Text with the Corrected Glyph Placement=================
use crate::backend::PlotBackend;

// Import the Text of a Label from the Label Module=================================================
use crate::label::format_axis_value;

// Import the Shared Types Constants and Helpers from the Chart Module==============================
use crate::chart::{
    AXIS_TITLE_SIZE, AxisLabels, CHART_MARGIN, COLORBAR_BAR_WIDTH, COLORBAR_MARGIN_LEFT,
    COLORBAR_MARGIN_RIGHT, ChartStyle, PlotError, PlotResult, PlotWindow, TICK_LABEL_SIZE,
    TITLE_GAP, X_LABEL_AREA_SIZE, check_range, crop_to_square, get_area_shares, get_chart_builder,
    get_heatmap_label_area, get_plot_font, get_rgb_buffer, get_rgba_handle, get_x_label_count,
    split_off_title,
};

// Import the Pixel Edges of the Cells from the Cell Edges Module===================================
use crate::cell_edges::CellEdges;

//==================================================================================================
// Interface
//==================================================================================================
// Declare the Panel beside a Heatmap with a Bar of Fixed Width and Its Labels======================
pub(crate) trait SidePanel {
    //==============================================================================================
    // Function Name: get_label_width
    //   Description: Get the width of the label area from the widest label and the caption.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_label_width<DB: DrawingBackend>(&self, root: &DrawingArea<DB, Shift>) -> u32;

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the bar with its labels and caption in an area.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw<DB: DrawingBackend>(
        &self,
        area: &DrawingArea<DB, Shift>,
        margins: (u32, u32),
        label_width: u32,
    ) -> PlotResult<()>;
}

//==================================================================================================
// Function Name: get_cell_heatmap_handle
//   Description: Draw colored cells on a square chart with any side panel beside it.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn get_cell_heatmap_handle(
    cell_colors: &[[u8; 4]],
    dims: (usize, usize),
    window: PlotWindow,
    labels: AxisLabels<'_>,
    style: ChartStyle<'_>,
    panel: Option<&impl SidePanel>,
) -> PlotResult<(Handle, [f32; 4])> {
    let PlotWindow { x_range, y_range } = window;
    // Refuse a Table without Cells and an Axis without a Length====================================
    check_range(&x_range)?;
    check_range(&y_range)?;
    if cell_colors.is_empty() {
        return Err(PlotError);
    }
    let AxisLabels { x_label, y_label } = labels;
    let ChartStyle {
        background_color,
        font_color,
        title,
        width: img_width,
        height: img_height,
        ..
    } = style;

    // Prepare the Drawing Area=====================================================================
    // Declare a Mutable Buffer to Store the RGB Values for the Image-------------------------------
    let mut rgb_buffer = get_rgb_buffer((img_width, img_height))?;

    let (edges, area) = {
        // Create the Drawing Canvas with the PlotBackend===========================================
        let root =
            PlotBackend::with_buffer(&mut rgb_buffer, (img_width, img_height)).into_drawing_area();

        // Fill the Background Color================================================================
        root.fill(&background_color)?;

        // Draw the Plot Title======================================================================
        let bottom_area = split_off_title(&root, title, font_color, VPos::Top)?;

        // Split the Bottom Area So the Panel Keeps a Bar of Fixed Width Next to Its Labels=========
        let label_width = panel.map_or(0, |panel| panel.get_label_width(&root));
        let panel_width = if panel.is_some() {
            COLORBAR_MARGIN_LEFT + COLORBAR_BAR_WIDTH + label_width + COLORBAR_MARGIN_RIGHT
        } else {
            0
        };
        if panel_width > img_width / 2 {
            return Err(PlotError);
        }
        let (plot_area, panel_area) = bottom_area.split_horizontally(img_width - panel_width);

        // Crop the Plot Area to a Centered Square==================================================
        // Keep the Height Cropped Away Which the Panel Margins below Need--------------------------
        let (area_width, area_height) = plot_area.dim_in_pixel();
        let extra_height = area_height - area_width.min(area_height);
        let plot_area = crop_to_square(plot_area);

        // Give Long Labels More Room and Leave the Same Height Free to Keep the Cells Square=======
        let y_label_area = get_heatmap_label_area(&y_range);
        let bottom_margin = CHART_MARGIN + y_label_area - X_LABEL_AREA_SIZE;

        // Take Fewer Labels When Long Ones Would Touch=============================================
        let num_label = get_x_label_count(&plot_area, y_label_area, &x_range, |value| {
            format_axis_value(value, &x_range)
        });

        // Build the Cartesian Chart================================================================
        let mut chart = get_chart_builder(&plot_area, y_label_area)
            .margin_bottom(bottom_margin)
            .build_cartesian_2d(x_range.clone(), y_range.clone())?;

        // Configure and Draw the Mesh==============================================================
        chart
            .configure_mesh()
            .x_desc(x_label)
            .y_desc(y_label)
            .axis_desc_style(get_plot_font(AXIS_TITLE_SIZE, FontStyle::Normal).color(&font_color))
            .label_style(get_plot_font(TICK_LABEL_SIZE, FontStyle::Normal).color(&font_color))
            .x_labels(num_label)
            .x_label_formatter(&|v| format_axis_value(*v, &x_range))
            .y_label_formatter(&|v| format_axis_value(*v, &y_range))
            .axis_style(font_color)
            .bold_line_style(font_color.mix(0.3))
            .light_line_style(font_color.mix(0.1))
            .draw()?;

        // Read the Pixel Edges of the Cells the Way the Chart Maps a Rectangle=====================
        let edges = CellEdges::new(chart.plotting_area(), (&x_range, &y_range), dims);
        let area = get_area_shares(
            chart.plotting_area().get_pixel_range(),
            (img_width, img_height),
        );

        // Draw the Panel Matching the Square Crop and the Bottom Margin of the Heatmap=============
        if let Some(panel) = panel {
            panel.draw(
                &panel_area,
                (
                    extra_height / 2 + TITLE_GAP,
                    extra_height / 2 + bottom_margin,
                ),
                label_width,
            )?;
        }

        // Present the Chart to the Buffer==========================================================
        root.present()?;
        (edges, area)
    };

    // Paint the Cells over the Plot Area Where the Last Cell of the Order Wins a Pixel=============
    edges.paint(&mut rgb_buffer, (img_width, img_height), cell_colors);

    // Return the Iced Image Handle with the Place of the Cells=====================================
    let handle = get_rgba_handle(&rgb_buffer, (img_width, img_height));
    Ok((handle, area))
}
