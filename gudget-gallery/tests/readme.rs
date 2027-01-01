//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::container;
use iced::{Element, Length, Point, Settings, Size, Theme};

// Import the Table of Values=======================================================================
use ndarray::Array2;

// Import the Widgets the README Shows==============================================================
use gudget::card::{get_card, get_plot_card};
use gudget::color::ColorPicker;
use gudget::date::{Date, DatePicker};
use gudget::dialog::{Answer, Answers, get_message_dialog};
use gudget::fonts;
use gudget::form::{
    FORM_ROW_SPACING, FieldText, FormRow, UnitChoice, get_dropdown_group, get_float_group_unit,
    get_form, get_slider_group,
};
use gudget::theme::{ThemeOption, get_window_color};

// Import the Plots=================================================================================
use gudget::plot::backend::register_plot_fonts;
use gudget::plot::chart::{AxisLabels, ChartStyle, HeatmapSpec, PlotWindow};
use gudget::plot::chart_view::ChartView;
use gudget::plot::colormap::ColorMap;
use gudget::plot::heatmap::get_heatmap_chart;
use gudget::plot::line_plot::{Line, LinesSpec, get_lines_chart};

// Import the 3D View===============================================================================
use gudget::model::mesh::{Mesh3D, get_next_version};
use gudget::model::model_view::{ModelDisplay, ModelView, ViewParts};
use gudget::model::render_backend::RenderBackend;
use gudget::model::viewport::ViewportEvent;

// Import the Examples and the Program of the Gallery===============================================
use gudget_gallery::examples::{Examples, Kind};
use gudget_gallery::model::{GearShape, get_gear};
use gudget_gallery::program::{self, Program};

// Import the Window without a Screen===============================================================
use iced_test::Simulator;

// Import Components from the Standard Library======================================================
use std::collections::BTreeSet;
use std::f32::consts::TAU;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

//==================================================================================================
// Constants
//==================================================================================================
// Read This File Again to Compare It with the README===============================================
const SOURCE: &str = include_str!("readme.rs");
const README: &str = include_str!("../../README.md");

// Define the Pictures of a Gear Turning by One Tooth===============================================
const NUM_FRAME: u16 = 20;

//==================================================================================================
// State
//==================================================================================================
struct App {
    // Define the Model of the Gear=================================================================
    gear: Arc<Mesh3D>,

    // Define the View of the Gear==================================================================
    model: ModelView,

    // Define the Text in the Box of the Length=====================================================
    length: String,

    // Define the Unit of the Length================================================================
    unit: &'static str,

    // Define the Chosen Metal======================================================================
    metal: &'static str,

    // Define the Level of Detail===================================================================
    detail: u8,
}

impl Default for App {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            gear: Arc::new(get_gear(GearShape::default())),
            model: ModelView::default(),
            length: String::from("25.000"),
            unit: "mm",
            metal: "Steel",
            detail: 5,
        }
    }
}

// Declare What the Mouse Does before a Picture=====================================================
#[derive(Clone, Copy)]
enum Act<'a> {
    // Define a Click on a Label====================================================================
    Click(&'a str),

    // Define a Place as Shares of the Width and the Height=========================================
    Point(f32, f32),
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Message {
    // Define the Message for the Typed Length======================================================
    Length(String),

    // Define the Message for the Confirmed Length==================================================
    LengthDone,

    // Define the Message for the Unit of the Length================================================
    Unit(&'static str),

    // Define the Message for the Metal=============================================================
    Metal(&'static str),

    // Define the Message for the Level of Detail===================================================
    Detail(u8),

    // Define the Message for the Mouse over the View===============================================
    Turned(ViewportEvent),

    // Define the Message for the Fit Button========================================================
    Fit,
}

//==================================================================================================
// The Code in the README
//==================================================================================================
impl App {
    //==============================================================================================
    // Function Name: heatmap
    //   Description: Draw a table of values with its colorbar.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn heatmap(theme: &Theme) -> Element<'static, Message> {
        let waves = Array2::from_shape_fn((400, 400), |(i, j)| {
            let [x, y] = [i, j].map(|k| k as f64 / 40.0);
            (x + y.sin()).sin() * (y / 2.0).cos()
        });
        let chart = get_heatmap_chart(
            &waves,
            HeatmapSpec {
                z_factor: 1.0,
                colormap: ColorMap::Viridis,
                include: None,
            },
            PlotWindow {
                x_range: 0.0..10.0,
                y_range: 0.0..10.0,
            },
            AxisLabels {
                x_label: "X [mm]",
                y_label: "Y [mm]",
            },
            Some("Height [mm]"),
            ChartStyle::new(theme, "Waves", 800),
        );
        ChartView::new(&chart).into()
    }

    //==============================================================================================
    // Function Name: line_plot
    //   Description: Draw three lines with their legend.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn line_plot(theme: &Theme) -> Element<'static, Message> {
        let x: Vec<f64> = (0..=400).map(|k| f64::from(k) / 16.0).collect();
        let [low, medium, high] = [0.03, 0.1, 0.3].map(|damping: f64| -> Vec<f64> {
            let swing = |x: &f64| (-damping * x).exp() * x.cos();
            x.iter().map(swing).collect()
        });
        let lines = [
            Line::new("Low", &x, &low),
            Line::new("Medium", &x, &medium),
            Line::new("High", &x, &high),
        ];
        let chart = get_lines_chart(
            LinesSpec {
                lines: &lines,
                ..LinesSpec::default()
            },
            AxisLabels {
                x_label: "Time [s]",
                y_label: "Height [mm]",
            },
            ChartStyle::new(theme, "Damping", 800),
        );
        ChartView::new(&chart).into()
    }

    //==============================================================================================
    // Function Name: model
    //   Description: Show a mesh to turn move and zoom with the mouse.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn model(&mut self, background: [u8; 3]) -> Element<'_, Message> {
        self.model.show(
            0,
            &self.gear,
            ModelDisplay {
                backend: RenderBackend::Cpu,
                background,
                line_thickness: 1,
                resolution: 1200,
                scale_factor: 1.0,
            },
        );
        self.model.get_view(
            Message::Turned,
            ViewParts {
                title: String::from("Gear"),
                on_fit: Some(Message::Fit),
                has_help: true,
                ..ViewParts::default()
            },
        )
    }

    //==============================================================================================
    // Function Name: form
    //   Description: Show a text box with a unit a dropdown and a slider.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn form(&self) -> Element<'_, Message> {
        let length = get_float_group_unit(
            FieldText {
                label: "Length:",
                hint: "Float",
                value: &self.length,
            },
            Message::Length,
            Message::LengthDone,
            UnitChoice {
                options: &["mm", "in"][..],
                selected: Some(self.unit),
                on_selected: Message::Unit,
            },
        );
        let metal = get_dropdown_group(
            "Metal:",
            &["Steel", "Bronze"][..],
            Some(self.metal),
            Message::Metal,
        );
        let detail = get_slider_group("Detail:", (1, 8), self.detail, Message::Detail);
        let rows = vec![length.into(), metal.into(), detail.into()];
        get_card("Part", get_form(rows, FORM_ROW_SPACING)).into()
    }
}

//==================================================================================================
// Helper Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_picture_folder
//   Description: Get the folder of the pictures of the README.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_picture_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/readme")
}

//==================================================================================================
// Function Name: get_part_folder
//   Description: Get the folder of the pictures that are joined to one afterwards.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_part_folder() -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/readme");
    fs::create_dir_all(&folder).expect("the folder");
    folder
}

//==================================================================================================
// Function Name: save
//   Description: Draw a view on the color of the window after any act of the mouse.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn save(
    file: &Path,
    option: ThemeOption,
    size: (f32, f32),
    act: Option<Act<'_>>,
    view: Element<'_, impl Clone>,
) {
    let view = container(view)
        .center(Length::Fill)
        .style(|theme| get_window_color(theme).into());
    let settings = Settings {
        default_font: fonts::REGULAR,
        fonts: fonts::BYTES.map(Into::into).to_vec(),
        ..Settings::default()
    };
    let mut window = Simulator::with_size(settings, Size::new(size.0, size.1), view);
    match act {
        Some(Act::Click(label)) => {
            window.click(label).expect(label);
        }
        Some(Act::Point(x, y)) => window.point_at(Point::new(x * size.0, y * size.1)),
        None => {}
    }

    // Drop the Name of the Renderer Which the Test Library Adds to the File========================
    let theme = option.resolve(iced::theme::Mode::None);
    let picture = window.snapshot(&theme).expect("the picture");
    let folder = file.with_extension("");
    let _ = fs::remove_dir_all(&folder);
    picture
        .matches_image(folder.join("picture"))
        .expect("the file");
    let mut files = fs::read_dir(&folder).expect("the folder");
    let drawn = files.next().expect("a file").expect("a file");
    fs::rename(drawn.path(), file).expect("the file");
    fs::remove_dir_all(&folder).expect("the folder");
}

//==================================================================================================
// Function Name: plot
//   Description: Put a plot on a card with some room around it.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn plot(view: Element<'_, Message>) -> Element<'_, Message> {
    container(get_plot_card(view)).padding(8).into()
}

//==================================================================================================
// Function Name: get_turned
//   Description: Turn a gear about its axis.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_turned(gear: &Mesh3D, angle: f32) -> Mesh3D {
    let (sin, cos) = angle.sin_cos();
    let turn = |[x, y, z]: [f32; 3]| [cos * x - sin * y, sin * x + cos * y, z];
    let mut turned = gear.clone();
    for point in turned.positions.iter_mut().chain(&mut turned.normals) {
        *point = turn(*point);
    }
    for line in &mut turned.silhouettes {
        line.normals = line.normals.map(turn);
    }
    turned.version = get_next_version();
    turned
}

//==================================================================================================
// Function Name: squash
//   Description: Drop the spaces and the last commas that depend on the width of a line.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn squash(code: &str) -> String {
    let code: String = code.split_whitespace().collect();
    code.replace(",)", ")")
        .replace(",]", "]")
        .replace(",}", "}")
}

//==================================================================================================
// Function Name: draw_theme
//   Description: Draw every picture of the README in one theme.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn draw_theme(option: ThemeOption) {
    register_plot_fonts();
    let get_file =
        |folder: PathBuf, name: &str| folder.join(format!("{name}-{option:?}.png").to_lowercase());
    let get_picture = |name: &str| get_file(get_picture_folder(), name);
    // Draw the Plots and the Form Whose Code Is in the README======================================
    let theme = option.resolve(iced::theme::Mode::None);
    let square = (600.0, 600.0);
    let mut app = App::default();
    save(
        &get_picture("heatmap"),
        option,
        square,
        None,
        plot(App::heatmap(&theme)),
    );
    save(
        &get_picture("line-plot"),
        option,
        square,
        Some(Act::Point(0.36, 0.52)),
        plot(App::line_plot(&theme)),
    );
    save(
        &get_picture("form"),
        option,
        (620.0, 290.0),
        None,
        container(app.form()).padding(8).into(),
    );

    // Turn the Gear by One Tooth After Which It Looks the Same=====================================
    let color = ChartStyle::new(&theme, "", 1).background_color;
    let background = [color.0, color.1, color.2];
    let gear = Arc::clone(&app.gear);
    let step = TAU / GearShape::default().num_tooth as f32 / f32::from(NUM_FRAME);
    for index in 0..NUM_FRAME {
        app.gear = Arc::new(get_turned(&gear, step * f32::from(index)));
        let file = get_file(get_part_folder(), &format!("gear-{index:02}"));
        save(&file, option, square, None, plot(app.model(background)));
    }

    // Draw the Examples of the Gallery=============================================================
    let mut examples = Examples::default();
    examples.progress.count = 5;
    let [short, tall] = [(400.0, 230.0), (400.0, 372.0)];
    for (name, kind, size) in [
        ("buttons", Kind::Button, short),
        ("choices", Kind::Selection, short),
        ("slider", Kind::Slider, short),
        ("table", Kind::Table, short),
        ("tiles", Kind::Tiles, short),
        ("progress", Kind::Progress, short),
        ("messages", Kind::MessageLine, short),
        ("text-input", Kind::TextInput, tall),
    ] {
        save(
            &get_picture(name),
            option,
            size,
            None,
            container(examples.view(kind)).padding(12).into(),
        );
    }
    let menu = container(examples.view(Kind::Menu)).padding(16);
    save(
        &get_picture("menu"),
        option,
        short,
        Some(Act::Click("File")),
        menu.into(),
    );

    // Open the Two Pickers near the Top and Ask a Question=========================================
    let show = |label, view| -> Element<'_, ()> {
        let form = get_form(vec![FormRow::new(label, view).into()], FORM_ROW_SPACING);
        container(form).height(Length::Fill).padding([14, 0]).into()
    };
    let day = Date::new(2027, 1, 14).expect("a date");
    let date = DatePicker::new(Some(day), day);
    save(
        &get_picture("date"),
        option,
        tall,
        Some(Act::Click("Jan 14, 2027")),
        show("Start:", date.get_view(|_| ())),
    );
    let color = ColorPicker::new([47, 111, 214]);
    save(
        &get_picture("color"),
        option,
        tall,
        Some(Act::Click("#2F6FD6")),
        show("Line:", color.get_view(|_| ())),
    );
    let get_answer = |label| Answer {
        label,
        on_press: Some(()),
    };
    let question = get_message_dialog(
        "Save the Changes?",
        String::from("The gear has changed."),
        Answers {
            accept: get_answer("Save"),
            cancel: Some(get_answer("Cancel")),
            other: None,
        },
    );
    save(
        &get_picture("dialog"),
        option,
        (540.0, 310.5),
        None,
        question,
    );

    // Draw the Window of the Whole Program=========================================================
    let mut program = Program::default();
    program.update(program::Message::ThemeSelected(option));
    program.draw();
    let file = get_file(get_part_folder(), "program");
    save(&file, option, (1200.0, 720.0), None, program.view());
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn readme_shows_the_code_of_this_file() {
    let source = squash(SOURCE);
    let highlights = README
        .split("## Highlights")
        .nth(1)
        .expect("the highlights");
    let highlights = highlights.split("\n## ").next().expect("the highlights");
    let codes: Vec<&str> = highlights
        .split("```rust,ignore\n")
        .skip(1)
        .filter_map(|part| part.split("```").next())
        .collect();
    assert!(codes.len() >= 3, "{} pieces of code", codes.len());
    for code in codes {
        assert!(source.contains(&squash(code)), "not in this file:\n{code}");
    }

    // Find Every Picture and No Picture Left Over==================================================
    let shown: BTreeSet<String> = README
        .split("assets/readme/")
        .skip(1)
        .filter_map(|part| part.split('"').next().map(String::from))
        .collect();
    let saved: BTreeSet<String> = fs::read_dir(get_picture_folder())
        .expect("the folder")
        .map(|file| {
            file.expect("a file")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(shown, saved);

    // Find Every File and Every Part of the Page behind a Link=====================================
    for part in README.split("href=\"").skip(1) {
        let link = part.split('"').next().expect("the link");
        if let Some(name) = link.strip_prefix('#') {
            let is_title = |line: &str| {
                let title = line.strip_prefix("## ").unwrap_or_default();
                title.to_lowercase().replace(' ', "-") == name
            };
            assert!(README.lines().any(is_title), "no part {name}");
        } else if !link.starts_with("https://") {
            let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(link);
            assert!(file.is_file(), "{link} is missing");
        }
    }
}

#[test]
#[ignore = "draws the pictures of the README again"]
fn draw_the_light_pictures() {
    draw_theme(ThemeOption::Light);
}

#[test]
#[ignore = "draws the pictures of the README again"]
fn draw_the_dark_pictures() {
    draw_theme(ThemeOption::Dark);
}
