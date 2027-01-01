//==================================================================================================
// Import
//==================================================================================================
// Import the Display Trait=========================================================================
use std::fmt::{self, Display};

// Import Components from the Iced Library==========================================================
use iced::Theme;
use iced::widget::image::Handle;

// Import Components from the Ndarray Library=======================================================
use ndarray::Array2;

// Import the Plots=================================================================================
use gudget::plot::category_heatmap::{get_category_heatmap_handle, get_graded_heatmap_handle};
use gudget::plot::chart::{
    AxisLabels, CategorySpec, ChartStyle, GradedSpec, HeatmapSpec, MarkerStyle, PlotWindow,
    empty_handle,
};
use gudget::plot::colormap::ColorMap;
use gudget::plot::heatmap::get_heatmap_handle;
use gudget::plot::line_plot::get_line_plot_handle;
use gudget::plot::marker::MarkerType;
use gudget::plot::note::get_noted_handle;
use gudget::plot::scatter_plot::{ScatterPlotData, ScatterPoint, get_scatter_plot_handle};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Side of a Plot in Pixels==============================================================
const RESOLUTION: u32 = 1200;

// Define the Number of Cells along Each Side of the Heatmaps=======================================
const NUM_CELL: usize = 400;

// Define the Labels of the Two Axes of the Heatmaps================================================
const PLANE: AxisLabels<'static> = AxisLabels {
    x_label: "X [mm]",
    y_label: "Y [mm]",
};

// Define the Names the Places the Color and the Radius of the Materials============================
const MATERIALS: [(&str, f64, f64, [u8; 3], u32); 6] = [
    ("Steel", 7.85, 205.0, [90, 120, 170], 16),
    ("Titanium", 4.43, 114.0, [120, 170, 120], 14),
    ("Aluminum", 2.70, 69.0, [200, 150, 80], 16),
    ("Magnesium", 1.77, 45.0, [170, 110, 170], 12),
    ("Alumina", 3.95, 370.0, [200, 100, 100], 14),
    ("Nylon", 1.14, 2.8, [110, 180, 190], 12),
];

//==================================================================================================
// Options
//==================================================================================================
// Declare the Plots of the Example=================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlotKind {
    // Define the Heatmap of a Table of Values======================================================
    Heatmap,

    // Define the Heatmap of Named Areas============================================================
    Categories,

    // Define the Heatmap of Named Areas with Values================================================
    Graded,

    // Define the Plot of Several Lines=============================================================
    Line,

    // Define the Plot of Named Points==============================================================
    Scatter,

    // Define the Plot in 3D========================================================================
    Model,
}

impl Display for PlotKind {
    //==============================================================================================
    // Function Name: fmt
    //   Description: Write the name of the plot.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Heatmap => "Heatmap",
            Self::Categories => "Categories",
            Self::Graded => "Graded",
            Self::Line => "Line",
            Self::Scatter => "Scatter",
            Self::Model => "3D Model",
        })
    }
}

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_field
//   Description: Get a made-up field with two hills on a disk and no value outside it.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_field() -> Array2<f64> {
    Array2::from_shape_fn((NUM_CELL, NUM_CELL), |(column, row)| {
        let [x, y] = [column, row].map(|k| 2.0 * (k as f64 + 0.5) / NUM_CELL as f64 - 1.0);
        let hill = |x0: f64, y0: f64, width: f64| {
            (-((x - x0).powi(2) + (y - y0).powi(2)) / width.powi(2)).exp()
        };
        if x.hypot(y) < 0.98 {
            80.0 * hill(0.35, 0.3, 0.4) + 50.0 * hill(-0.4, -0.35, 0.3) + 5.0
        } else {
            f64::NAN
        }
    })
}

//==================================================================================================
// Function Name: get_plot_handle
//   Description: Draw one plot of the example in the colors of a theme.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_plot_handle(kind: PlotKind, colormap: ColorMap, theme: &Theme) -> Handle {
    let title = kind.to_string();
    let style = ChartStyle::new(theme, &title, RESOLUTION);
    let window = || PlotWindow {
        x_range: -10.0..10.0,
        y_range: -10.0..10.0,
    };
    match kind {
        // Leave the Model to the Page of the 3D Models=============================================
        PlotKind::Model => empty_handle(),
        PlotKind::Heatmap => {
            let spec = HeatmapSpec {
                z_factor: 1.0,
                colormap,
                include: None,
            };
            let handle = get_heatmap_handle(
                &get_field(),
                spec,
                window(),
                PLANE,
                Some("Height [µm]"),
                style,
            );
            get_noted_handle(&handle, &["Example Data"])
        }
        PlotKind::Categories => {
            let names = ["Low", "Middle", "High"].map(String::from);
            let classes = get_field().mapv(|value| (value / 30.0).floor().clamp(0.0, 2.0));
            let spec = CategorySpec {
                names: &names,
                colormap,
                highlight: None,
                legend: Some("Level"),
            };
            get_category_heatmap_handle(&classes, spec, window(), PLANE, style)
        }
        PlotKind::Graded => {
            let field = get_field();
            let values = field.mapv(|value| if value > 30.0 { value / 90.0 } else { f64::NAN });
            let spec = GradedSpec {
                values: &values,
                colormap,
                legend: Some("Share"),
            };
            get_graded_heatmap_handle(&field, spec, window(), PLANE, style)
        }
        PlotKind::Line => {
            let x: Vec<f64> = (0..=40).map(|k| 0.25 * f64::from(k)).collect();
            let y: Vec<f64> = x
                .iter()
                .map(|x| (-0.3 * x).exp() * (2.0 * x).cos())
                .collect();
            let marker = MarkerStyle {
                marker_type: MarkerType::Circle,
                size: 6,
                line_thickness: 3,
            };
            let labels = AxisLabels {
                x_label: "Time [s]",
                y_label: "Displacement [mm]",
            };
            get_line_plot_handle(&x, &y, marker, labels, style)
        }
        PlotKind::Scatter => {
            let points = MATERIALS.map(|(label, x, y, color, radius)| ScatterPoint {
                x,
                y,
                label,
                color,
                radius,
                is_chosen: label == "Titanium",
            });
            let data = ScatterPlotData {
                points: &points,
                ratio_symbol: Some("E/ρ"),
            };
            let labels = AxisLabels {
                x_label: "Density [g/cm³]",
                y_label: "Elastic Modulus [GPa]",
            };
            get_scatter_plot_handle(data, labels, style)
        }
    }
}
