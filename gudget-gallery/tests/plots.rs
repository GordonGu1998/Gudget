//==================================================================================================
// Import
//==================================================================================================
// Import the Plots under Test======================================================================
use gudget_gallery::plots::{PlotKind, get_plot_handle};
use gudget_gallery::program::{Message, Part, Program};
use gudget_plot::category_heatmap::{get_category_heatmap_handle, get_graded_heatmap_handle};
use gudget_plot::chart::{
    AxisLabels, CategorySpec, ChartStyle, GradedSpec, HeatmapSpec, MarkerStyle, PlotWindow,
    get_rgba_handle,
};
use gudget_plot::colorbar::{Colorbar, get_center_shift};
use gudget_plot::colormap::ColorMap;
use gudget_plot::heatmap::get_heatmap_handle;
use gudget_plot::label::{format_axis_value, get_colorbar_ticks, get_label_text};
use gudget_plot::line_plot::get_line_plot_handle;
use gudget_plot::marker::MarkerType;
use gudget_plot::note::get_noted_handle;
use gudget_plot::scatter_plot::{ScatterPlotData, ScatterPoint, get_scatter_plot_handle};

// Import Components from the Iced and the Ndarray Library==========================================
use iced::widget::image::Handle;
use iced::{Element, Settings, Size, Theme};
use iced_test::Simulator;
use ndarray::Array2;

// Import the Range of an Axis======================================================================
use std::ops::Range;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Labels of the Axes====================================================================
const LABELS: AxisLabels<'static> = AxisLabels {
    x_label: "X",
    y_label: "Y",
};

// Define the Marker of the Lines===================================================================
const MARKER: MarkerStyle = MarkerStyle {
    marker_type: MarkerType::Cross,
    size: 5,
    line_thickness: 2,
};

//==================================================================================================
// Helper Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_pixels
//   Description: Get the size of an image with its pixels.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_pixels(handle: &Handle) -> (u32, u32, Vec<[u8; 3]>) {
    let Handle::Rgba {
        width,
        height,
        pixels,
        ..
    } = handle
    else {
        panic!("a plot is made of pixels");
    };
    let pixels = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| [p[0], p[1], p[2]])
        .collect();
    (*width, *height, pixels)
}

//==================================================================================================
// Function Name: draw
//   Description: Draw a table as a heatmap on a square plot.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn draw(data: &Array2<f64>, range: &Range<f64>, colormap: ColorMap, side: u32) -> Handle {
    let spec = HeatmapSpec {
        z_factor: 1.0,
        colormap,
        include: None,
    };
    let window = PlotWindow {
        x_range: range.clone(),
        y_range: range.clone(),
    };
    let style = ChartStyle::new(&Theme::Light, "Title", side);
    get_heatmap_handle(data, spec, window, LABELS, Some("Caption"), style)
}

//==================================================================================================
// Function Name: get_center
//   Description: Get the mean column and row of the pixels of one color left of the colorbar.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_center(handle: &Handle, color: [u8; 3]) -> Option<(f64, f64)> {
    let (width, _, pixels) = get_pixels(handle);
    let places: Vec<(f64, f64)> = pixels
        .iter()
        .enumerate()
        .filter(|(index, pixel)| **pixel == color && index % (width as usize) < 750)
        .map(|(index, _)| {
            let index = index as u32;
            (f64::from(index % width), f64::from(index / width))
        })
        .collect();
    let count = places.len() as f64;
    (places.len() > 100).then(|| {
        let (x, y) = places
            .iter()
            .fold((0.0, 0.0), |sum, p| (sum.0 + p.0, sum.1 + p.1));
        (x / count, y / count)
    })
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn heatmap_puts_each_value_in_its_cell() {
    // Mark One Corner Each with the Lowest the Highest and No Value================================
    let mut data = Array2::from_elem((3, 3), 5.0);
    data[[0, 0]] = 0.0;
    data[[2, 0]] = 10.0;
    data[[0, 2]] = f64::NAN;
    let handle = draw(&data, &(0.0..3.0), ColorMap::Viridis, 1000);
    let low = get_center(&handle, [68, 1, 84]).expect("the lowest color");
    let high = get_center(&handle, [253, 231, 37]).expect("the highest color");
    let middle = get_center(&handle, ColorMap::Viridis.get_rgb(0.5)).expect("the middle color");

    // Expect the First Index along X and the Second Upward=========================================
    assert!(
        low.0 < middle.0 && middle.0 < high.0,
        "{low:?} {middle:?} {high:?}"
    );
    assert!((low.1 - high.1).abs() < 2.0, "{low:?} {high:?}");
    assert!(middle.1 < low.1, "{middle:?} is not above {low:?}");

    // Expect the Cell without a Value to Show the Background with Its Grid=========================
    let (width, _, pixels) = get_pixels(&handle);
    let mirrored = |place: (f64, f64)| (place.1 - 2.0 * (low.1 - middle.1), place.0);
    let (row, column) = mirrored(low);
    let color = pixels[row as usize * width as usize + column as usize + 7];
    assert!(
        color.iter().all(|part| *part > 180),
        "{color:?} is not the background"
    );
}

#[test]
fn a_heatmap_stands_without_its_colorbar_and_title() {
    // Draw the Three Kinds of Heatmaps in the Lowest Color with and without Their Legend
    let data = Array2::zeros((4, 4));
    let window = || PlotWindow {
        x_range: 0.0..1.0,
        y_range: 0.0..1.0,
    };
    let colormap = ColorMap::Viridis;
    let names = [String::from("A"), String::from("B")];
    let get_width = |kind: usize, legend: Option<&str>, title: &str| {
        let style = ChartStyle::new(&Theme::Light, title, 1000);
        let handle = match kind {
            0 => {
                let spec = HeatmapSpec {
                    z_factor: 1.0,
                    colormap,
                    include: Some(1.0),
                };
                get_heatmap_handle(&data, spec, window(), LABELS, legend, style)
            }
            1 => {
                let spec = CategorySpec {
                    names: &names,
                    colormap,
                    highlight: None,
                    legend,
                };
                get_category_heatmap_handle(&data, spec, window(), LABELS, style)
            }
            _ => {
                let spec = GradedSpec {
                    values: &data,
                    colormap,
                    legend,
                };
                get_graded_heatmap_handle(&data, spec, window(), LABELS, style)
            }
        };

        // Measure the Cells along the Row in the Middle and the Colors That Only a Legend Has======
        let (width, height, pixels) = get_pixels(&handle);
        let row = (height / 2 * width) as usize;
        let lowest = colormap.get_rgb(0.0);
        let cells = pixels[row..row + width as usize]
            .iter()
            .filter(|pixel| **pixel == lowest)
            .count();
        let highest = colormap.get_rgb(1.0);
        let is_near = |pixel: &[u8; 3]| (0..3).all(|k| pixel[k].abs_diff(highest[k]) < 8);
        (cells, pixels.iter().any(is_near))
    };
    for kind in 0..3 {
        let (narrow, has_legend) = get_width(kind, Some("Caption"), "Title");
        assert!(has_legend, "{kind} has a legend");
        let (wide, has_legend) = get_width(kind, None, "Title");
        assert!(!has_legend, "{kind} has no legend");
        assert!(wide > narrow + 20, "{kind} fills the room: {narrow} {wide}");
        let (widest, _) = get_width(kind, None, "");
        assert!(
            widest > wide + 20,
            "{kind} takes the title: {wide} {widest}"
        );
    }
}

#[test]
fn heatmap_draws_every_size_and_sign_of_value() {
    // Expect One Color for One Value of Any Size===================================================
    let range = 0.0..1.0;
    let count = |handle: &Handle, share: f64| {
        let color = ColorMap::Viridis.get_rgb(share);
        let (_, _, pixels) = get_pixels(handle);
        pixels.iter().filter(|pixel| **pixel == color).count()
    };
    for value in [0.0, 1e-5, 1001.0, 101_325.0, -5e6, 1e12] {
        let data = Array2::from_elem((3, 3), value);
        let handle = draw(&data, &range, ColorMap::Viridis, 600);
        let num_pixel = count(&handle, 0.0);
        assert!(num_pixel > 10_000, "{value} fills {num_pixel} pixels");
    }

    // Expect Tiny Differences to Show Unless They Are Noise and a Negative Factor to Turn the Sign=
    let table = Array2::from_shape_fn((4, 4), |(i, j)| (i * 4 + j) as f64);
    let get = |scale: f64, z_factor: f64, noise: f64| {
        let spec = HeatmapSpec {
            z_factor,
            colormap: ColorMap::Viridis,
            include: None,
        };
        let window = PlotWindow {
            x_range: range.clone(),
            y_range: range.clone(),
        };
        let style = ChartStyle {
            noise,
            ..ChartStyle::new(&Theme::Light, "Title", 600)
        };
        let data = table.mapv(|value| value * scale);
        get_heatmap_handle(&data, spec, window, LABELS, Some("Caption"), style)
    };
    assert!(count(&get(1e-12, 1.0, 0.0), 1.0) > 1000);
    assert!(count(&get(1e-12, 1.0, 1e-9), 1.0) < 1000);
    assert!(get_pixels(&get(1.0, -1.0, 0.0)) == get_pixels(&get(-1.0, 1.0, 0.0)));
}

#[test]
fn labels_of_an_axis_never_touch() {
    // Find the Labels as Dark Columns with Wide Gaps in the Band below the Axis====================
    for (low, high) in [
        (0.0, 1e-10),
        (1000.0, 1000.0001),
        (0.0, 10.0),
        (-3e-5, 4e-5),
    ] {
        let style = ChartStyle::new(&Theme::Light, "", 1000);
        let handle = get_line_plot_handle(&[low, high], &[0.0, 1.0], MARKER, LABELS, style);
        let (width, _, pixels) = get_pixels(&handle);
        let width = width as usize;
        let is_dark = |x: usize, y: usize| pixels[y * width + x][0] < 120;
        let axis = (width / 2..width)
            .rev()
            .find(|&y| (200..900).all(|x| is_dark(x, y)))
            .expect("the axis");
        let columns: Vec<usize> = (0..width)
            .filter(|&x| (axis + 12..axis + 34).any(|y| is_dark(x, y)))
            .collect();
        let gaps: Vec<usize> = columns.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let num_label = 1 + gaps.iter().filter(|gap| **gap >= 12).count();
        assert!(num_label >= 3, "{low} to {high} has {num_label} labels");
        assert!(
            columns.len() / num_label < 150,
            "{low} to {high} has labels that touch"
        );
    }

    // Expect a Free Column between the Title of the Vertical Axis and Its Long Labels==============
    let handle = draw(&Array2::eye(4), &(0.0..5e-6), ColorMap::Viridis, 1000);
    let (width, _, pixels) = get_pixels(&handle);
    let width = width as usize;
    let is_free = |x: usize| (0..width).all(|y| pixels[y * width + x][0] > 200);
    let title = (0..width).find(|&x| !is_free(x)).expect("the title");
    let end = (title..width).find(|&x| is_free(x)).expect("its end");
    let rows: Vec<usize> = (0..width)
        .filter(|&y| (title..end).any(|x| pixels[y * width + x][0] <= 200))
        .collect();
    let height = rows[rows.len() - 1] - rows[0];
    assert!(height < 100, "the title and the labels touch");
}

#[test]
fn heatmap_reads_a_turned_table() {
    let data = Array2::from_shape_fn((40, 30), |(i, j)| (i * 3 + j * j) as f64);
    let turned = Array2::from_shape_fn((30, 40), |(j, i)| data[[i, j]]).reversed_axes();
    let pictures =
        [&data, &turned].map(|table| get_pixels(&draw(table, &(0.0..1.0), ColorMap::Plasma, 600)));
    assert!(!turned.is_standard_layout());
    assert!(pictures[0].0 == 600 && pictures[0] == pictures[1]);
}

#[test]
fn color_maps_are_the_published_ones() {
    // Compare the Ends and the Middle with the Tables of Matplotlib================================
    for (map, colors) in [
        (
            ColorMap::Viridis,
            [[68, 1, 84], [33, 145, 140], [253, 231, 37]],
        ),
        (
            ColorMap::Plasma,
            [[13, 8, 135], [203, 71, 120], [240, 249, 33]],
        ),
        (
            ColorMap::Inferno,
            [[0, 0, 4], [187, 55, 84], [252, 255, 164]],
        ),
        (ColorMap::Jet, [[0, 0, 127], [127, 255, 127], [127, 0, 0]]),
    ] {
        for (share, color) in [0.0, 0.5, 1.0].into_iter().zip(colors) {
            let rgb = map.get_rgb(share);
            let is_near = rgb.iter().zip(color).all(|(a, b)| a.abs_diff(b) <= 1);
            assert!(is_near, "{map} at {share} is {rgb:?} and not {color:?}");
        }

        // Expect the Ends for Every Share beyond Them==============================================
        assert_eq!(map.get_rgb(-3.0), map.get_rgb(0.0));
        assert_eq!(map.get_rgb(f64::INFINITY), map.get_rgb(1.0));
        assert_eq!(map.get_rgb(f64::NAN), map.get_rgb(0.0));
    }
}

#[test]
fn labels_keep_the_ends_and_round_values() {
    let ticks = get_colorbar_ticks(0.3, 9.7);
    assert_eq!((ticks[0], ticks[ticks.len() - 1]), (0.3, 9.7));
    let inner = &ticks[1..ticks.len() - 1];
    assert!(
        inner.len() >= 2 && inner.iter().all(|tick| tick % 2.0 == 0.0),
        "{ticks:?}"
    );
    assert_eq!(get_label_text(-0.0001, 2), "0.00");
    assert_eq!(get_label_text(-1.5, 1), "-1.5");

    // Expect Small Values to Read Apart and Usual Ones to Stay as They Are=========================
    for (value, range, label) in [
        (5e-6, 0.0..5e-6, "5e-6"),
        (2.5e-6, 0.0..5e-6, "2.5e-6"),
        (0.0, 0.0..5e-6, "0"),
        (-1e-12, -2e-12..0.0, "-1e-12"),
        (1.00002, 1.0..1.0001, "1.00002"),
        (0.25, 0.0..1.0, "0.25"),
        (300.0, 0.0..500.0, "300"),
    ] {
        assert_eq!(format_axis_value(value, &range), label);
    }
}

#[test]
fn odd_numbers_never_stop_a_plot() {
    let values = [f64::NAN, f64::INFINITY, 0.0, -1.0, 1e300, 1e-300, 5e-324];
    let names = [String::from("A"), String::from("B")];
    let ranges = [
        0.0..1.0,
        1.0..0.0,
        0.0..0.0,
        f64::NAN..1.0,
        0.0..f64::INFINITY,
        0.0..1e300,
        0.0..5e-324,
    ];
    for side in [0, 299, 300, u32::MAX] {
        let style = ChartStyle::new(&Theme::Dark, "Title", side);
        for (range, value) in ranges
            .iter()
            .flat_map(|range| values.map(|value| (range, value)))
        {
            for size in [(0, 0), (0, 3), (1, 1), (3, 2)] {
                let data = Array2::from_shape_fn(size, |(i, _)| if i == 0 { 2.0 } else { value });
                let window = || PlotWindow {
                    x_range: range.clone(),
                    y_range: range.clone(),
                };
                draw(&data, range, ColorMap::Jet, side);
                let spec = CategorySpec {
                    names: &names,
                    colormap: ColorMap::Jet,
                    highlight: Some(9),
                    legend: Some("Caption"),
                };
                get_category_heatmap_handle(&data, spec, window(), LABELS, style);
                let spec = GradedSpec {
                    values: &Array2::zeros((2, 2)),
                    colormap: ColorMap::Jet,
                    legend: Some("Caption"),
                };
                get_graded_heatmap_handle(&data, spec, window(), LABELS, style);
            }
        }

        // Expect Two Tables of Different Sizes to Give an Empty Picture============================
        for sizes in [[(5, 5), (2, 2)], [(2, 2), (5, 5)], [(2, 3), (3, 2)]] {
            let [data, values] = sizes.map(Array2::zeros);
            let spec = GradedSpec {
                values: &values,
                colormap: ColorMap::Jet,
                legend: None,
            };
            let window = PlotWindow {
                x_range: 0.0..1.0,
                y_range: 0.0..1.0,
            };
            let handle = get_graded_heatmap_handle(&data, spec, window, LABELS, style);
            assert_eq!(get_pixels(&handle).0, 1, "{sizes:?}");
        }
        for size in [i32::MIN, -1, i32::MAX] {
            let marker = MarkerStyle {
                marker_type: MarkerType::Circle,
                size,
                line_thickness: size,
            };
            get_line_plot_handle(&[0.0, 1.0], &[0.0, 1.0], marker, LABELS, style);
        }
        for (x, y) in values.iter().flat_map(|x| values.map(|y| (*x, y))) {
            get_line_plot_handle(&[x, 1.0], &[y, 2.0], MARKER, LABELS, style);
            get_line_plot_handle(&[x], &[y, 2.0], MARKER, LABELS, style);
            let point = |x: f64, y: f64| ScatterPoint {
                x,
                y,
                label: "A",
                color: [0; 3],
                radius: 5,
                is_chosen: true,
            };
            let data = ScatterPlotData {
                points: &[point(x, y), point(1.0, 2.0)],
                ratio_symbol: Some("E"),
            };
            get_scatter_plot_handle(data, LABELS, style);
        }
    }
    get_line_plot_handle(
        &[],
        &[],
        MARKER,
        LABELS,
        ChartStyle::new(&Theme::Dark, "", 400),
    );
}

#[test]
fn line_plot_leaves_out_a_missing_point() {
    let style = ChartStyle::new(&Theme::Light, "Title", 600);
    let get = |x: &[f64], y: &[f64]| get_pixels(&get_line_plot_handle(x, y, MARKER, LABELS, style));
    let whole = get(&[0.0, 1.0, 3.0], &[1.0, 2.0, 0.0]);
    assert_eq!(whole.0, 600);
    assert!(whole == get(&[0.0, 1.0, 2.0, 3.0], &[1.0, 2.0, f64::NAN, 0.0]));
    assert_eq!(get(&[2.0], &[1.0]).0, 600, "one point has no plot");
}

#[test]
fn notes_stay_in_the_bottom_left_corner() {
    let plain = get_rgba_handle(&vec![255; 600 * 600 * 3], (600, 600));
    let noted = get_pixels(&get_noted_handle(&plain, &["First", "Second"])).2;
    let changed: Vec<usize> = (0..noted.len()).filter(|i| noted[*i] != [255; 3]).collect();
    assert!(!changed.is_empty());
    let short = Handle::from_rgba(600, 600, vec![255; 600]);
    get_noted_handle(&short, &["First"]);
    assert!(changed.iter().all(|i| i % 600 < 300 && i / 600 > 400));
}

#[test]
fn colorbar_draws_every_range() {
    for range in [
        (0.0, 12.0),
        (3.0, 3.0),
        (1.0, 0.0),
        (f64::NAN, 1.0),
        (1e12, 1e12),
        (-1e300, -1e300),
        (0.0, 1e-300),
        (-5e-324, 5e-324),
        (-1e308, 1e308),
    ] {
        let view: Element<'_, ()> =
            Colorbar::new(range, 0.0, ColorMap::Viridis, "Height", 2.0).view();
        let mut window = Simulator::with_size(Settings::default(), Size::new(300.0, 500.0), view);
        window.snapshot(&Theme::Light).expect("the picture");
    }
    assert!(get_center_shift(1000, 1.0, 12.0) < 0.0 && get_center_shift(0, 0.0, 0.0).is_finite());
}

#[test]
fn program_draws_a_plot_again_only_when_it_changes() {
    let mut program = Program::default();
    assert!(
        program.image.is_none(),
        "a plot is drawn before it is shown"
    );
    program.update(Message::PartSelected(Part::Outputs));
    let get_id = |program: &Program| program.image.as_ref().expect("the plot").id();
    let first = get_id(&program);
    program.update(Message::Pressed);
    assert_eq!(first, get_id(&program));
    for message in [
        Message::ColorMapSelected(ColorMap::Inferno),
        Message::PlotSelected(PlotKind::Line),
        Message::SystemModeChanged(iced::theme::Mode::Light),
    ] {
        let before = get_id(&program);
        program.update(message);
        assert_ne!(before, get_id(&program));
    }
    for kind in [PlotKind::Categories, PlotKind::Graded, PlotKind::Scatter] {
        let handle = get_plot_handle(kind, ColorMap::Viridis, &Theme::Light);
        assert_eq!(get_pixels(&handle).0, 1200, "{kind} is empty");
    }
}
