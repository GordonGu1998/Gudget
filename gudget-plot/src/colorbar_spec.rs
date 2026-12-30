//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Standard Library======================================================
use std::ops::Range;

// Import Components from the Plotters Library======================================================
use plotters::coord::Shift;
use plotters::coord::ranged1d::{DefaultFormatting, KeyPointHint, Ranged};
use plotters::coord::types::RangedCoordf64;
use plotters::drawing::DrawingArea;
use plotters::prelude::{ChartBuilder, DrawingBackend, FontStyle, RGBColor, Rectangle};
use plotters::style::Color;

// Import the Options from the Colormap Module======================================================
use crate::colormap::ColorMap;

// Import Functions from the Algorithms Heatmap Module==============================================
use crate::label::{get_colorbar_decimals, get_colorbar_ticks, get_label_text};

// Import the Shared Types Constants and Helpers from the Chart Module==============================
use crate::chart::{
    AXIS_TITLE_SIZE, COLORBAR_CAPTION_GAP, COLORBAR_CAPTION_SIZE, COLORBAR_MARGIN_LEFT,
    COLORBAR_MARGIN_RIGHT, PlotResult, TICK_LABEL_SIZE, X_LABEL_AREA_SIZE, get_plot_font,
};

// Import the Panel beside a Heatmap Which the Colorbar Implements==================================
use crate::cell_heatmap::SidePanel;

//==================================================================================================
// State
//==================================================================================================
// Declare the Value Axis of a Colorbar Whose Ticks Are Given=======================================
pub(crate) struct ColorbarRange {
    // Define the Linear Axis over the Range of the Values==========================================
    pub(crate) axis: RangedCoordf64,

    // Define the Values Where the Ticks and Their Labels Are Drawn=================================
    pub(crate) ticks: Vec<f64>,
}

// Declare the Range the Ticks and the Caption of the Colorbar beside a Field=======================
pub(crate) struct ColorbarSpec<'a> {
    // Define the Smallest and the Largest Value and the Labeled Values with Their Decimals=========
    min_val: f64,
    max_val: f64,
    ticks: Vec<f64>,
    decimals: usize,

    // Define the Caption along the Bar the Color Map and the Color of the Texts====================
    caption: &'a str,
    colormap: ColorMap,
    font_color: RGBColor,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Ranged for ColorbarRange {
    type FormatOption = DefaultFormatting;
    type ValueType = f64;

    //==============================================================================================
    // Function Name: map
    //   Description: Map a value to the drawing coordinate exactly as the linear axis does.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn map(&self, value: &f64, limit: (i32, i32)) -> i32 {
        self.axis.map(value, limit)
    }

    //==============================================================================================
    // Function Name: key_points
    //   Description: Give the ticks regardless of the number of labels plotters would choose.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn key_points<Hint: KeyPointHint>(&self, _hint: Hint) -> Vec<f64> {
        self.ticks.clone()
    }

    //==============================================================================================
    // Function Name: range
    //   Description: Give the range of the values.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn range(&self) -> Range<f64> {
        self.axis.range()
    }
}

impl<'a> ColorbarSpec<'a> {
    //==============================================================================================
    // Function Name: new
    //   Description: Label the ends and the round values of the range or a flat field once.
    //     Edit Date: Dec 26th, 2026.
    //==============================================================================================
    pub(crate) fn new(
        range: (f64, f64),
        is_flat: bool,
        caption: &'a str,
        look: (ColorMap, RGBColor),
    ) -> Self {
        let (min_val, max_val) = range;
        let ticks = if is_flat {
            vec![min_val]
        } else {
            get_colorbar_ticks(min_val, max_val)
        };
        Self {
            min_val,
            max_val,
            ticks,
            decimals: get_colorbar_decimals(min_val, max_val, is_flat),
            caption,
            colormap: look.0,
            font_color: look.1,
        }
    }

    //==============================================================================================
    // Function Name: get_label
    //   Description: Write the label of a value with the decimals of the colorbar.
    //     Edit Date: Dec 26th, 2026.
    //==============================================================================================
    fn get_label(&self, value: f64) -> String {
        format!(" {} ", get_label_text(value, self.decimals))
    }
}

impl SidePanel for ColorbarSpec<'_> {
    //==============================================================================================
    // Function Name: get_label_width
    //   Description: Get the width of the label area from the widest tick label and the caption.
    //     Edit Date: Nov 24th, 2026.
    //==============================================================================================
    fn get_label_width<DB: DrawingBackend>(&self, root: &DrawingArea<DB, Shift>) -> u32 {
        let label_font = get_plot_font(TICK_LABEL_SIZE, FontStyle::Normal).color(&self.font_color);
        let widest_label = self
            .ticks
            .iter()
            .map(|&tick| {
                root.estimate_text_size(&self.get_label(tick), &label_font)
                    .map_or(0, |size| size.0)
            })
            .max()
            .unwrap_or(0);
        widest_label + COLORBAR_CAPTION_SIZE + COLORBAR_CAPTION_GAP
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the gradient with its axis ticks labels and caption in an area.
    //     Edit Date: Nov 24th, 2026.
    //==============================================================================================
    fn draw<DB: DrawingBackend>(
        &self,
        area: &DrawingArea<DB, Shift>,
        margins: (u32, u32),
        label_width: u32,
    ) -> PlotResult<()> {
        let font_color = self.font_color;
        let (min_val, max_val) = (self.min_val, self.max_val);
        let val_range = max_val - min_val;

        // Build the Colorbar Chart Area============================================================
        let mut cbar_chart = ChartBuilder::on(area)
            .margin_top(margins.0 as i32)
            .margin_bottom(margins.1 as i32)
            .margin_left(COLORBAR_MARGIN_LEFT)
            .margin_right(COLORBAR_MARGIN_RIGHT)
            .x_label_area_size(X_LABEL_AREA_SIZE)
            .right_y_label_area_size(label_width)
            .build_cartesian_2d(
                0.0f64..1.0f64,
                ColorbarRange {
                    axis: (min_val..max_val).into(),
                    ticks: self.ticks.clone(),
                },
            )?;

        // Configure and Draw the Colorbar Mesh=====================================================
        cbar_chart
            .configure_mesh()
            .disable_x_mesh()
            .disable_x_axis()
            .disable_y_mesh()
            .y_desc(self.caption)
            .axis_desc_style(get_plot_font(AXIS_TITLE_SIZE, FontStyle::Normal).color(&font_color))
            .label_style(get_plot_font(TICK_LABEL_SIZE, FontStyle::Normal).color(&font_color))
            .y_label_formatter(&|v| self.get_label(*v))
            .axis_style(font_color)
            .draw()?;

        // Draw the Colorbar Gradient===============================================================
        let steps = 200;
        cbar_chart.draw_series((0..steps).map(|i| {
            let norm_y0 = i as f64 / steps as f64;
            let norm_y1 = (i + 1) as f64 / steps as f64;

            let true_y0 = min_val + norm_y0 * val_range;
            let true_y1 = min_val + norm_y1 * val_range;

            let [red, green, blue] = self.colormap.get_rgb(norm_y0);
            let p_color = RGBColor(red, green, blue);

            Rectangle::new([(0.0, true_y0), (1.0, true_y1)], p_color.filled())
        }))?;
        Ok(())
    }
}
