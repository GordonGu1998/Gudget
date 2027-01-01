//==================================================================================================
// Import
//==================================================================================================
// Import the Plots under Test======================================================================
use gudget::plot::axis::Scale;
use gudget::plot::category_heatmap::{get_category_heatmap_handle, get_graded_heatmap_handle};
use gudget::plot::chart::{
    AxisLabels, CategorySpec, ChartStyle, GradedSpec, HeatmapSpec, MarkerStyle, PlotWindow,
    get_rgba_handle,
};
use gudget::plot::chart_view::ChartView;
use gudget::plot::colorbar::{Colorbar, get_center_shift};
use gudget::plot::colormap::ColorMap;
use gudget::plot::heatmap::{get_heatmap_chart, get_heatmap_handle};
use gudget::plot::label::{format_axis_value, get_colorbar_ticks, get_label_text};
use gudget::plot::line_plot::{Line, LinesSpec, get_line_plot_handle, get_lines_chart};
use gudget::plot::marker::MarkerType;
use gudget::plot::note::get_noted_handle;
use gudget::plot::reading::{Chart, Reading};
use gudget::plot::scatter_plot::{ScatterPlotData, ScatterPoint, get_scatter_plot_handle};
use gudget_gallery::plots::{PlotKind, get_plot_handle};
use gudget_gallery::program::{Message, Part, Program};

// Import Components from the Iced and the Ndarray Library==========================================
use iced::widget::{container, image::Handle};
use iced::{Color, Element, Event, Length, Point, Settings, Size, Theme, mouse};
use ndarray::Array2;

// Import the Window without a Screen===============================================================
use iced_test::Simulator;
use iced_test::core::{clipboard, renderer, renderer::Headless};
use iced_test::runtime::UserInterface;
use iced_test::runtime::user_interface::{Cache, State};

// Import the Range of an Axis and a Clock==========================================================
use std::ops::Range;
use std::time::Instant;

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
// Function Name: draw_lines
//   Description: Draw lines with the same scale on both axes.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn draw_lines(lines: &[Line<'_>], scale: Scale) -> Chart {
    let spec = LinesSpec {
        lines,
        x_scale: scale,
        y_scale: scale,
        ..LinesSpec::default()
    };
    let labels = AxisLabels {
        x_label: "Time [s]",
        y_label: "Height [mm]",
    };
    get_lines_chart(spec, labels, ChartStyle::new(&Theme::Light, "Title", 1000))
}

//==================================================================================================
// Function Name: get_values
//   Description: Get the title and the rows of a reading as one text.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_values(reading: Option<Reading>) -> String {
    let reading = reading.expect("a reading");
    let rows = reading.rows.iter();
    let rows = rows.map(|row| format!("{}={}", row.name, row.value));
    let title = reading.title.into_iter();
    title.chain(rows).collect::<Vec<String>>().join(", ")
}

//==================================================================================================
// Function Name: find_rows
//   Description: Get the rows of the picture with a long piece of one color.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn find_rows(chart: &Chart, color: Color) -> Vec<usize> {
    let (width, _, pixels) = get_pixels(&chart.get_handle());
    let [red, green, blue, _] = color.into_rgba8();
    let is_drawn = |row: &[[u8; 3]]| {
        let count = row.iter().filter(|p| **p == [red, green, blue]).count();
        count > 30
    };
    let rows = pixels.chunks(width as usize).enumerate();
    rows.filter(|(_, row)| is_drawn(row))
        .map(|(index, _)| index)
        .collect()
}

//==================================================================================================
// Function Name: get_frames
//   Description: Get the picture at every place of the mouse and whether a new one is asked for.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_frames(
    chart: &Chart,
    (width, height): (u32, u32),
    places: &[(f32, f32)],
) -> Vec<(bool, Vec<u8>)> {
    // Load the Typeface of Gudget into the Window==================================================
    let settings = Settings {
        fonts: gudget::fonts::BYTES.map(Into::into).to_vec(),
        ..Settings::default()
    };
    let _ = Simulator::<()>::with_settings(settings, container(""));

    // Draw the Plot at Every Place of the Mouse====================================================
    let mut renderer = iced_test::futures::futures::executor::block_on(
        <iced::Renderer as Headless>::new(gudget::fonts::REGULAR, 16.into(), Some("tiny-skia")),
    )
    .expect("the renderer");
    let mut cache = Cache::new();
    let mut frames = Vec::new();
    for &(left, top) in places {
        let view: Element<'_, ()> = ChartView::new(chart).into();
        let view = container(view).center(Length::Fill);
        let space = Size::new(width as f32, height as f32);
        let mut window = UserInterface::build(view, space, cache, &mut renderer);
        let position = Point::new(left, top);
        let cursor = mouse::Cursor::Available(position);
        let event = Event::Mouse(mouse::Event::CursorMoved { position });
        let clipboard = &mut clipboard::Null;
        let (state, _) = window.update(&[event], cursor, &mut renderer, clipboard, &mut Vec::new());
        let State::Updated { redraw_request, .. } = state else {
            panic!("the window is up to date");
        };
        let style = renderer::Style {
            text_color: Color::BLACK,
        };
        window.draw(&mut renderer, &Theme::Light, &style, cursor);
        cache = window.into_cache();
        let picture = renderer.screenshot(Size::new(width, height), 1.0, Color::WHITE);
        frames.push((
            redraw_request == iced::window::RedrawRequest::NextFrame,
            picture,
        ));
    }
    frames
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
    // Draw the Three Kinds of Heatmaps in the Lowest Color with and without Their Legend===========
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

#[test]
fn lines_stand_at_equal_steps_of_their_scale() {
    // Draw Three Flat Lines a Factor of Ten Apart==================================================
    let x = [1.0, 10.0, 100.0];
    let colors = [[255, 0, 0], [0, 128, 0], [0, 0, 255]].map(|[r, g, b]| Color::from_rgb8(r, g, b));
    for (scale, share) in [(Scale::Logarithmic, 0.5), (Scale::Linear, 9.0 / 99.0)] {
        let values = x.map(|value| [value; 3]);
        let lines = [0, 1, 2].map(|k| Line::new("Line", &x, &values[k]).color(colors[k]));
        let chart = draw_lines(&lines, scale);

        // Leave Out the Stroke of the Legend above the Plot========================================
        let get_middle = |color| {
            let rows = find_rows(&chart, color);
            let rows: Vec<usize> = rows.into_iter().filter(|row| *row > 190).collect();
            rows.iter().sum::<usize>() as f64 / rows.len() as f64
        };
        let [low, middle, high] = colors.map(get_middle);
        let found = (low - middle) / (low - high);
        assert!((found - share).abs() < 0.005, "{scale} {found}");

        // Read the Same Places=====================================================================
        let reading = chart.read([share, 0.5]).expect("a reading");
        let mark = reading.rows[1].mark.expect("a mark");
        let expected = 0.05 / 1.1 + share / 1.1;
        assert!(
            (mark.place[1] - expected).abs() < 1.0e-9,
            "{scale} {mark:?}"
        );
        assert_eq!(mark.color, colors[1]);
    }
}

#[test]
fn a_reading_follows_every_line() {
    // Read a Fine Line at Its Point and a Coarse One between Two Points============================
    let fine = [0.0, 1.0, 2.0, 3.0, 4.0];
    let squares = fine.map(|x| x * x);
    let coarse = Line::new("Coarse", &[4.0, 0.0], &[40.0, 0.0]);
    let short = Line::new("Short", &[0.0, 1.0], &[2.0e-6, 0.0]);
    let lines = [Line::new("Fine", &fine, &squares), coarse, short];
    let chart = draw_lines(&lines, Scale::Linear);
    for (place, expected) in [
        (
            0.27,
            "Time 1.000 s, Fine=1.000 mm, Coarse=10.00 mm, Short=0 mm",
        ),
        (0.7, "Time 3.000 s, Fine=9.000 mm, Coarse=30.00 mm"),
        (0.0, "Time 0 s, Fine=0 mm, Coarse=0 mm, Short=2.000e-6 mm"),
    ] {
        assert_eq!(get_values(chart.read([place, 0.5])), expected);
    }
    for place in [[-0.1, 0.5], [0.5, 1.1], [f64::NAN, 0.5]] {
        assert_eq!(chart.read(place), None);
    }

    // Follow the Drawn Straight Line on Logarithmic Axes and Skip a Value without a Place==========
    let steep = Line::new("Steep", &[1.0, 100.0], &[1.0, 1.0e4]);
    let points = Line::new("Points", &[0.0, 10.0, 100.0], &[5.0, 5.0, -1.0]);
    let chart = draw_lines(&[steep, points], Scale::Logarithmic);
    let expected = "Time 10.00 s, Steep=100.0 mm, Points=5.000 mm";
    assert_eq!(get_values(chart.read([0.45, 0.5])), expected);

    // Show Only Real Points of a Line That Turns Back==============================================
    let x = [0.0, 10.0, 0.2, 9.0];
    let round = Line::new("Round", &x, &[1.0, 2.0, 3.0, 4.0]);
    let chart = draw_lines(&[round, Line::new("Middle", &[5.0], &[1.0])], Scale::Linear);
    let expected = "Time 5.000 s, Middle=1.000 mm";
    assert_eq!(get_values(chart.read([0.5, 0.5])), expected);
    let expected = "Time 9.000 s, Round=4.000 mm";
    assert_eq!(get_values(chart.read([0.9, 0.5])), expected);
}

#[test]
fn a_reading_finds_the_cell_of_a_heatmap() {
    // Give Every Cell Its Own Value in Another Unit and Leave One Empty============================
    let mut data = Array2::from_shape_fn((4, 2), |(i, j)| (10 * i + j) as f64);
    data[[3, 1]] = f64::NAN;
    let spec = HeatmapSpec {
        z_factor: 0.1,
        colormap: ColorMap::Viridis,
        include: None,
    };
    let labels = AxisLabels {
        x_label: "X [mm]",
        y_label: "Y",
    };
    let draw = |caption| {
        let window = PlotWindow {
            x_range: 0.0..8.0,
            y_range: -1.0..1.0,
        };
        let style = ChartStyle::new(&Theme::Light, "Title", 1000);
        get_heatmap_chart(&data, spec, window, labels, caption, style)
    };
    let chart = draw(Some("Height [m]"));
    for (place, expected) in [
        ([0.0, 0.0], "X=1.000 mm, Y=-0.5000, Height=0 m"),
        ([0.3, 0.9], "X=3.000 mm, Y=0.5000, Height=110.0 m"),
        ([1.0, 0.0], "X=7.000 mm, Y=-0.5000, Height=300.0 m"),
        ([1.0, 1.0], "X=7.000 mm, Y=0.5000, Height=–"),
    ] {
        assert_eq!(get_values(chart.read(place)), expected);
    }
    let reading = chart.read([1.0, 0.0]).expect("a reading");
    let mark = reading.rows[2].mark.expect("a mark");
    assert_eq!(mark.color, Color::from_rgb8(253, 231, 37));
    let expected = "X=1.000 mm, Y=-0.5000, Value=0";
    assert_eq!(get_values(draw(None).read([0.0, 0.0])), expected);
}

#[test]
fn a_legend_names_two_or_more_lines() {
    // Find the Strokes above the Plot in the Fixed Colors==========================================
    let (x, y) = ([0.0, 1.0], [0.0, 1.0]);
    let blue = Color::from_rgb8(0x25, 0x63, 0xEB);
    let orange = Color::from_rgb8(0xDD, 0x5A, 0x0C);
    let get_strokes = |chart: &Chart, color| {
        let rows = find_rows(chart, color);
        rows.into_iter()
            .filter(|row| *row < 400)
            .collect::<Vec<usize>>()
    };
    let one = draw_lines(&[Line::new("One", &x, &y)], Scale::Linear);
    assert_eq!(get_strokes(&one, blue), []);
    let two = [Line::new("One", &x, &y), Line::new("Two", &x, &y)];
    let chart = draw_lines(&two, Scale::Linear);
    let strokes = get_strokes(&chart, orange);
    assert_eq!(get_strokes(&chart, blue), strokes);
    assert!((5..=7).contains(&strokes.len()), "{strokes:?}");
    let spec = LinesSpec {
        lines: &two,
        has_legend: false,
        ..LinesSpec::default()
    };
    let bare = get_lines_chart(spec, LABELS, ChartStyle::new(&Theme::Light, "Title", 1000));
    assert_eq!(get_strokes(&bare, orange), []);

    // Start a New Row for a Long Name and Keep Most of the Picture for the Plot====================
    let name = "A name that takes more than half of the row";
    let long = [Line::new(name, &x, &y); 2];
    let strokes = get_strokes(&draw_lines(&long, Scale::Linear), orange);
    assert!(
        strokes[0] > get_strokes(&chart, orange)[0] + 30,
        "{strokes:?}"
    );
    let red = Color::from_rgb8(255, 0, 0);
    let many = [Line::new(name, &x, &y).color(red); 40];
    let strokes = find_rows(&draw_lines(&many, Scale::Linear), red);
    let last = strokes.last().expect("a legend");
    assert!((250..500).contains(last), "{last}");
}

#[test]
fn a_chart_never_fails_on_strange_lines() {
    let (x, up) = ([1.0, 2.0, 3.0], [1.0e-3, 1.0, 1.0e3]);
    let is_drawn =
        |lines: &[Line<'_>], scale| get_pixels(&draw_lines(lines, scale).get_handle()).0 > 1;
    for scale in Scale::ALL {
        // Draw Nothing without a Point That Has a Place============================================
        assert!(!is_drawn(&[], scale));
        assert!(!is_drawn(&[Line::new("None", &[], &[])], scale));
        assert!(!is_drawn(&[Line::new("None", &x, &[f64::NAN; 3])], scale));
        assert!(draw_lines(&[], scale).read([0.5, 0.5]).is_none());

        // Draw a Single Point a Flat Line an Empty One beside Another and Any Size of Value========
        assert!(is_drawn(&[Line::new("Point", &[2.0], &[2.0])], scale));
        assert!(is_drawn(&[Line::new("Flat", &x, &[5.0; 3])], scale));
        let lines = [Line::new("None", &[], &[]), Line::new("Up", &x, &up)];
        assert!(is_drawn(&lines, scale));
        assert!(is_drawn(
            &[Line::new("Far", &x, &[1.0e-200, 1.0, 1.0e200])],
            scale
        ));
    }
    assert!(!is_drawn(
        &[Line::new("Low", &x, &[-1.0; 3])],
        Scale::Logarithmic
    ));

    // Stop at Values So Small That the Space below Them Reaches Zero===============================
    let tiny = [5.0e-324, 1.0, 2.0];
    let lines = [Line::new("Tiny", &x, &tiny)];
    assert!(!is_drawn(&lines, Scale::Logarithmic));
}

#[test]
fn a_chart_shows_its_values_only_under_the_mouse() {
    // Move the Mouse from a Corner over the Plot and Away Again====================================
    let x = [0.0, 1.0, 2.0];
    let chart = draw_lines(&[Line::new("One", &x, &x)], Scale::Linear);
    let frames = get_frames(
        &chart,
        (500, 400),
        &[(60.0, 10.0), (250.0, 200.0), (60.0, 10.0), (5.0, 5.0)],
    );

    // Ask for a Frame over the Plot and Once More to Clear It======================================
    let requests: Vec<bool> = frames.iter().map(|(is_asked, _)| *is_asked).collect();
    assert_eq!(requests, [false, true, true, false]);
    assert!(frames[0].1 == frames[2].1, "the values are gone");

    // Expect the Box Right of the Rule and Left of It When Its Name Is Too Long====================
    for (name, left_side, right_side) in [
        ("One", 225..280, 350..450),
        ("Upper Line", 0..100, 225..280),
    ] {
        let chart = draw_lines(&[Line::new(name, &x, &x)], Scale::Linear);
        let frames = get_frames(&chart, (500, 400), &[(60.0, 10.0), (250.0, 200.0)]);
        let changed: Vec<usize> = (0..200_000)
            .filter(|k| frames[0].1[4 * k..4 * k + 4] != frames[1].1[4 * k..4 * k + 4])
            .map(|k| k % 500)
            .collect();
        let left = changed.iter().min().expect("a change");
        let right = changed.iter().max().expect("a change");
        assert!(
            left_side.contains(left) && right_side.contains(right),
            "{name}: {left} {right}"
        );
    }
}

#[test]
fn a_jumping_line_stays_inside_its_plot() {
    // Draw Noise with One Point High above and One Far below All Others============================
    let num_point = 300_000;
    let x: Vec<f64> = (0..num_point).map(f64::from).collect();
    let mut y: Vec<f64> = x.iter().map(|x| (x * x).sin()).collect();
    y[num_point as usize / 2 + 77] = 9.0;
    y[num_point as usize / 2 - 77] = -9.0;
    let mut times = Vec::new();
    for count in [600, num_point as usize] {
        let (x, y) = (&x[x.len() / 2 - count / 2..], &y[y.len() / 2 - count / 2..]);
        let color = Color::from_rgb8(255, 0, 0);
        let line = Line::new("Noise", &x[..count], &y[..count]).color(color);
        let start = Instant::now();
        let chart = draw_lines(&[line], Scale::Linear);
        times.push(start.elapsed().as_secs_f64());

        // Find the Line from Its Peak to Its Lowest Point and Nowhere Else=========================
        let (width, _, pixels) = get_pixels(&chart.get_handle());
        let is_red = |pixel: &[u8; 3]| *pixel == [255, 0, 0];
        let rows = pixels.chunks(width as usize);
        let counts: Vec<usize> = rows
            .map(|row| row.iter().filter(|pixel| is_red(pixel)).count())
            .collect();
        let drawn: Vec<usize> = (0..counts.len()).filter(|row| counts[*row] > 0).collect();
        let [top, bottom] = [drawn[0], drawn[drawn.len() - 1]];
        let height = (bottom - top) as f64;
        assert!(
            (height - 754.0 / 1.1).abs() < 8.0,
            "{count}: {top} {bottom}"
        );
        for row in [top + 20, bottom - 20] {
            assert!((2..9).contains(&counts[row]), "{count}: one point");
        }
    }

    // Expect Far Less Time Than Drawing Every Point Takes==========================================
    assert!(times[1] < 40.0 * times[0], "{times:?}");
}

#[test]
fn a_short_logarithmic_axis_has_several_labels() {
    let point = |x, y| ScatterPoint {
        x,
        y,
        label: "",
        color: [0, 0, 255],
        radius: 5,
        is_chosen: false,
    };
    let points = [point(2.0, 0.2), point(6.0, 0.6)];
    let data = ScatterPlotData {
        points: &points,
        ratio_symbol: None,
    };
    let style = ChartStyle::new(&Theme::Light, "Title", 1000);
    let handle = get_scatter_plot_handle(data, LABELS, style);
    let (width, _, pixels) = get_pixels(&handle);

    // Count the Strong Lines of the Grid Which Stand at the Labels=================================
    let is_line = |column: &u32| {
        let shades = (200..700).map(|row| pixels[(row * width + column) as usize][0]);
        shades.filter(|shade| (150..225).contains(shade)).count() > 400
    };
    let num_line = (160..950).filter(is_line).count();
    assert_eq!(num_line, 4, "lines at 2 3 5 and 7");
}

#[test]
fn values_of_many_lines_stay_in_the_window() {
    // Draw More Lines Than the Box Has Room For with the Lowest One in Red=========================
    let x = [0.0, 1.0, 2.0];
    let values: Vec<[f64; 3]> = (0..40).map(|k| [f64::from(k); 3]).collect();
    let red = Color::from_rgb8(255, 0, 0);
    let mut lines: Vec<Line<'_>> = values
        .iter()
        .map(|y| Line::new("Line", &x, y).color(Color::from_rgb8(0, 0, 255)))
        .collect();
    lines[0] = lines[0].color(red);
    let chart = draw_lines(&lines, Scale::Linear);
    let places = [(20.0, 5.0), (200.0, 330.0), (200.0, 140.0)];
    let frames = get_frames(&chart, (400, 400), &places);
    let away = &frames[0].1;

    // Expect a Margin below the Box and the Red Line in It Only near the Mouse=====================
    let [low, high] = [&frames[1].1, &frames[2].1].map(|picture| {
        let get_change = |k: &usize| {
            let places = 4 * k..4 * k + 3;
            let changes = places.map(|place| picture[place].abs_diff(away[place]));
            changes.max().unwrap_or(0)
        };

        // Leave the Soft Shadow of the Box Aside===================================================
        let changed: Vec<usize> = (0..160_000).filter(|k| get_change(k) > 40).collect();
        let last = changed.iter().max().expect("a change") / 400;
        assert!(last < 392, "the box ends at {last}");
        let is_key = |k: &&usize| picture[4 * **k..4 * **k + 3] == [255, 0, 0];
        changed.iter().filter(is_key).count()
    });
    assert!(low > high + 10, "{low} {high}");
}
