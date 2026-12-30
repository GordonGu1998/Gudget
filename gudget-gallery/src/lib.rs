//! The example of Gudget: a made-up bearing program that shows every widget and computes nothing.

//==================================================================================================
// Declaration
//==================================================================================================
// Declare the Plots and the 3D Models of the Example===============================================
pub mod model;
pub mod plots;

//==================================================================================================
// Import
//==================================================================================================
// Import the Display Trait=========================================================================
use std::fmt::{self, Display};

// Import the Time an Operation Has Taken===========================================================
use std::time::Duration;

// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;
use iced::widget::{Row, column, container, row, rule, stack, text};
use iced::{Alignment, Element, Length, Subscription, keyboard};

// Import the Theme and the Icons===================================================================
use gudget::Icon;
use gudget::theme::ThemeOption;

// Import the Bars and the Pages====================================================================
use gudget::bar::{get_nav_bar, get_side_bar, get_top_bar};
use gudget::menu::{Menu, MenuItem, get_menu_bar};
use gudget::page::{Frame, get_centered_page, get_frame, get_page_row, get_single_card_page};

// Import the Buttons===============================================================================
use gudget::button::{
    ResetKind, get_eye_switch, get_header_button, get_primary_button, get_quiet_button,
    get_reset_button, get_toggle_button, get_undo_button,
};

// Import the Cards=================================================================================
use gudget::card::{
    get_card, get_card_with_actions, get_card_with_info_and_actions, get_centered, get_form_column,
    get_plot_card,
};

// Import the Dialogs===============================================================================
use gudget::dialog::{
    Answer, Answers, Progress, Stage, StageState, Status, get_dialog_layers, get_message_dialog,
    get_progress_dialog, get_progress_width,
};

// Import the Forms=================================================================================
use gudget::form::{
    FORM_GAP, FORM_INPUT_WIDTH, FORM_ROW_SPACING, FORM_WIDE_ROW_SPACING, FieldText, FormItem,
    UnitChoice, get_card_note, get_centered_under_input, get_checkbox, get_dropdown_group,
    get_float_group, get_float_group_unit, get_form, get_integer_group, get_present_rows,
    get_read_only_group, get_read_only_unit_row, get_slider_group, get_text_box,
};

// Import the Texts of Numbers======================================================================
use gudget::entry::{
    get_unit_text, validate_fraction, validate_integer_input, validate_positive_float,
};

// Import the Accent of a Caption===================================================================
use gudget::style::get_accent_text_style;

// Import the Messages the Pills the Tables and the Tiles===========================================
use gudget::help::{Severity, get_info_icon, get_inline_message};
use gudget::pill::{
    get_compact_legend_chip, get_corner_menu, get_legend_chip, get_note_stack,
    get_pill_icon_button, get_pill_toggle, get_segmented_pill,
};
use gudget::table::{TableColumn, TableRow, get_numbered_table};
use gudget::tile::get_tile_selector;

// Import the Color Maps and the Image of a Plot====================================================
use gudget_plot::allocated_image::AllocatedImage;
use gudget_plot::chart::empty_handle;
use gudget_plot::colormap::ColorMap;

// Import the Choice between the Graphics Card and the Processor====================================
use gudget_model::render_backend::get_render_backend;

// Import the Plots and the 3D Models of the Example================================================
use crate::model::{ModelMessage, ModelPage};
use crate::plots::{PlotKind, get_plot_handle};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Side of the Empty Plot================================================================
const PLOT_SIDE: f32 = 640.0;

// Define the Gap between the Floating Controls and the Edge of the Plot============================
const PLOT_INSET: f32 = 10.0;

// Define the Fewest and the Most Pads==============================================================
const PAD_RANGE: (u32, u32) = (3, 24);

// Define the Color of the Legend===================================================================
const LEGEND_COLOR: [u8; 3] = [90, 190, 210];

//==================================================================================================
// Options
//==================================================================================================
// Declare the Main Parts of the Program============================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Settings,
    Inputs,
    Outputs,
}

// Declare the Domains of the Inputs================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    Bearing,
    Controls,
    Solver,
}

// Declare the Pages of the Bearing=================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Geometry,
    Loads,
}

// Declare the Units of a Length====================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthUnit {
    Millimeter,
    Inch,
}

// Declare the Shapes of a Pad======================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadShape {
    Sector,
    Circle,
}

impl LengthUnit {
    pub const ALL: [Self; 2] = [Self::Millimeter, Self::Inch];

    //==============================================================================================
    // Function Name: to_si
    //   Description: Get the size of the unit in meters.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    pub fn to_si(self) -> f64 {
        match self {
            Self::Millimeter => 1e-3,
            Self::Inch => 0.0254,
        }
    }
}

impl Display for LengthUnit {
    //==============================================================================================
    // Function Name: fmt
    //   Description: Write the symbol of the unit.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Millimeter => "mm",
            Self::Inch => "in",
        })
    }
}

impl PadShape {
    pub const ALL: [Self; 2] = [Self::Sector, Self::Circle];
}

impl Display for PadShape {
    //==============================================================================================
    // Function Name: fmt
    //   Description: Write the name of the shape.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Sector => "Sector",
            Self::Circle => "Circle",
        })
    }
}

//==================================================================================================
// State
//==================================================================================================
// Declare the Selections and the Texts of the Example==============================================
pub struct Gallery {
    // Define the Theme and the Mode of the System==================================================
    pub theme: ThemeOption,
    pub system_mode: iced::theme::Mode,

    // Define the Selected Bars=====================================================================
    pub part: Part,
    pub domain: Domain,
    pub page: Page,

    // Define the Numbers of the Bearing in Meters with Their Texts and Units=======================
    pub radius: f64,
    pub radius_text: String,
    pub radius_unit: LengthUnit,
    pub pads: u32,
    pub pads_text: String,
    pub offset: f64,
    pub offset_text: String,
    pub shape: PadShape,
    pub level: u8,

    // Define the Rows of the Table with the Selected One===========================================
    pub loads: Vec<[String; 2]>,
    pub selected: Option<usize>,

    // Define the Switches==========================================================================
    pub is_3d: bool,
    pub is_shown: bool,
    pub is_on: bool,
    pub is_second: bool,
    pub is_asking: bool,

    // Define Whether the Operation in Work Is Paused===============================================
    pub work: Option<bool>,

    // Define the Plot of the Outputs with Its Color Map and the Image Drawn When They Change=======
    pub plot: PlotKind,
    pub color_map: ColorMap,
    pub image: Option<Handle>,

    // Define the Page of the 3D Models=============================================================
    pub model: ModelPage,
}

impl Default for Gallery {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            theme: ThemeOption::System,
            system_mode: iced::theme::Mode::None,
            part: Part::Inputs,
            domain: Domain::Bearing,
            page: Page::Geometry,
            radius: 0.050,
            radius_text: String::from("50.000"),
            radius_unit: LengthUnit::Millimeter,
            pads: 8,
            pads_text: String::from("8"),
            offset: 0.6,
            offset_text: String::from("0.600"),
            shape: PadShape::Sector,
            level: 3,
            loads: vec![
                [String::from("0.000"), String::from("500.000")],
                [String::from("1.000"), String::from("750.000")],
            ],
            selected: Some(0),
            is_3d: false,
            is_shown: true,
            is_on: true,
            is_second: false,
            is_asking: false,
            work: None,
            plot: PlotKind::Heatmap,
            color_map: ColorMap::Viridis,
            image: None,
            model: ModelPage::default(),
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Messages of the Theme=============================================================
    ThemeSelected(ThemeOption),
    SystemModeChanged(iced::theme::Mode),

    // Define the Message Naming the Graphics of the Window=========================================
    GraphicsReceived(iced::system::Information),

    // Define the Message of the Menu Which Restarts the Example====================================
    Restarted,

    // Define the Messages of the Bars==============================================================
    PartSelected(Part),
    DomainSelected(Domain),
    PageSelected(Page),

    // Define the Messages of the Form==============================================================
    RadiusChanged(String),
    RadiusSubmitted,
    RadiusUnitSelected(LengthUnit),
    PadsChanged(String),
    PadsSubmitted,
    PadsStepped(bool),
    OffsetChanged(String),
    OffsetSubmitted,
    ShapeSelected(PadShape),
    LevelChanged(u8),

    // Define the Messages of the Table=============================================================
    LoadChanged(usize, usize, String),
    LoadPressed(usize),
    LoadDeleted(usize),
    LoadAdded,

    // Define the Messages of the Switches==========================================================
    ViewSelected(bool),
    ShownToggled(bool),
    OnPressed,
    SecondToggled(bool),
    DialogToggled(bool),

    // Define the Messages of the Operation=========================================================
    WorkStarted,
    WorkPaused(bool),
    WorkCancelled,

    // Define the Messages of the Plots=============================================================
    PlotSelected(PlotKind),
    ColorMapSelected(ColorMap),
    ModelChanged(ModelMessage),

    // Define the Message of a Button That Only Shows Its Look======================================
    Pressed,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Gallery {
    //==============================================================================================
    // Update Logic
    //==============================================================================================
    pub fn update(&mut self, message: Message) {
        // Remember What the Plot on the Screen Was Drawn With======================================
        let key = (self.plot, self.color_map, self.theme());
        let is_same_plot = |now: &Self| key == (now.plot, now.color_map, now.theme());
        match message {
            Message::ThemeSelected(theme) => self.theme = theme,
            Message::SystemModeChanged(mode) => self.system_mode = mode,
            Message::GraphicsReceived(information) => {
                self.model.backend = get_render_backend(
                    &information.graphics_backend,
                    &information.graphics_adapter,
                    None,
                );
            }
            Message::Restarted => {
                let backend = self.model.backend;
                *self = Self {
                    theme: self.theme,
                    system_mode: self.system_mode,
                    ..Self::default()
                };
                self.model.backend = backend;
            }
            Message::PartSelected(part) => self.part = part,
            Message::DomainSelected(domain) => self.domain = domain,
            Message::PageSelected(page) => self.page = page,
            Message::RadiusChanged(text) => self.radius_text = text,
            Message::RadiusSubmitted => {
                let unit = self.radius_unit.to_si();
                (self.radius, self.radius_text) = validate_positive_float(
                    &self.radius_text,
                    self.radius,
                    |value| value * unit,
                    |value| value / unit,
                );
            }
            Message::RadiusUnitSelected(unit) => {
                self.radius_unit = unit;
                self.radius_text = get_unit_text(self.radius, unit.to_si());
            }
            Message::PadsChanged(text) => self.pads_text = text,
            Message::PadsSubmitted => {
                (self.pads, self.pads_text) =
                    validate_integer_input(&self.pads_text, self.pads, PAD_RANGE.0, PAD_RANGE.1);
            }
            Message::PadsStepped(is_up) => {
                let pads = if is_up { self.pads + 1 } else { self.pads - 1 };
                self.pads = pads.clamp(PAD_RANGE.0, PAD_RANGE.1);
                self.pads_text = self.pads.to_string();
            }
            Message::OffsetChanged(text) => self.offset_text = text,
            Message::OffsetSubmitted => {
                (self.offset, self.offset_text) = validate_fraction(&self.offset_text, self.offset);
            }
            Message::ShapeSelected(shape) => self.shape = shape,
            Message::LevelChanged(level) => self.level = level,
            Message::LoadChanged(index, slot, text) => self.loads[index][slot] = text,
            Message::LoadPressed(index) => self.selected = Some(index),
            Message::LoadDeleted(index) => {
                self.loads.remove(index);
                self.selected = None;
            }
            Message::LoadAdded => self.loads.push(Default::default()),
            Message::ViewSelected(is_3d) => self.is_3d = is_3d,
            Message::ShownToggled(is_shown) => self.is_shown = is_shown,
            Message::OnPressed => self.is_on = !self.is_on,
            Message::SecondToggled(is_on) => self.is_second = is_on,
            Message::DialogToggled(is_asking) => self.is_asking = is_asking,
            Message::WorkStarted => (self.is_asking, self.work) = (false, Some(false)),
            Message::WorkPaused(is_paused) => self.work = Some(is_paused),
            Message::WorkCancelled => self.work = None,
            Message::PlotSelected(plot) => self.plot = plot,
            Message::ColorMapSelected(color_map) => self.color_map = color_map,
            Message::ModelChanged(message) => self.model.update(message),
            Message::Pressed => {}
        }

        // Draw the Plot Again Only When It Changes and Only While It Is Shown======================
        if !is_same_plot(self) {
            self.image = None;
        }
        match (self.part, self.plot) {
            (Part::Outputs, PlotKind::Model) => self.model.sync(&self.theme()),
            (Part::Outputs, plot) if self.image.is_none() => {
                self.image = Some(get_plot_handle(plot, self.color_map, &self.theme()));
            }
            _ => {}
        }
    }

    //==============================================================================================
    // Theme Logic
    //==============================================================================================
    pub fn theme(&self) -> iced::Theme {
        self.theme.resolve(self.system_mode)
    }

    //==============================================================================================
    // Subscription Logic
    //==============================================================================================
    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::system::theme_changes().map(Message::SystemModeChanged),
            keyboard::listen().filter_map(get_shortcut_message),
        ])
    }

    //==============================================================================================
    // View Logic
    //==============================================================================================
    pub fn view(&self) -> Element<'_, Message> {
        // Define the Bar at the Bottom=============================================================
        let nav_bar = get_nav_bar(
            &[
                (Part::Settings, Icon::Settings, "Settings"),
                (Part::Inputs, Icon::FileInput, "Inputs"),
                (Part::Outputs, Icon::FileOutput, "Outputs"),
            ],
            self.part,
            Message::PartSelected,
        );

        // Define the Bar at the Top of Each Part===================================================
        let top_bar = match self.part {
            Part::Settings => {
                get_top_bar(&[((), Icon::Palette, "Theme")], (), |()| Message::Pressed)
            }
            Part::Inputs => get_top_bar(
                &[
                    (Domain::Bearing, Icon::CircleDot, "Bearing"),
                    (Domain::Controls, Icon::ToggleRight, "Controls"),
                    (Domain::Solver, Icon::Play, "Solver"),
                ],
                self.domain,
                Message::DomainSelected,
            ),
            Part::Outputs => get_top_bar(
                &[
                    (PlotKind::Heatmap, Icon::Grid3x3, "Heatmap"),
                    (PlotKind::Categories, Icon::Layers, "Categories"),
                    (PlotKind::Graded, Icon::Blend, "Graded"),
                    (PlotKind::Line, Icon::ChartLine, "Line"),
                    (PlotKind::Scatter, Icon::ChartScatter, "Scatter"),
                    (PlotKind::Model, Icon::Box, "3D Model"),
                ],
                self.plot,
                Message::PlotSelected,
            ),
        };

        // Define the Sidebar of the Bearing========================================================
        let side_bar = (self.part == Part::Inputs && self.domain == Domain::Bearing).then(|| {
            get_side_bar(
                &[
                    (Page::Geometry, Icon::Ruler, "Geometry"),
                    (Page::Loads, Icon::Weight, "Loads"),
                ],
                self.page,
                Message::PageSelected,
            )
        });

        // Define the Page==========================================================================
        let page = match (self.part, self.domain, self.page) {
            (Part::Settings, ..) => self.get_settings_page(),
            (Part::Outputs, ..) if self.plot == PlotKind::Model => {
                let model = self.model.view().map(Message::ModelChanged);
                container(get_plot_card(model)).center(Length::Fill).into()
            }
            (Part::Outputs, ..) => self.get_outputs_page(),
            (_, Domain::Bearing, Page::Geometry) => self.get_geometry_page(),
            (_, Domain::Bearing, Page::Loads) => self.get_loads_page(),
            (_, Domain::Controls, _) => self.get_controls_page(),
            (_, Domain::Solver, _) => self.get_solver_page(),
        };

        let window = get_frame(Frame {
            menu_bar: Some(self.get_menu_bar()),
            top_bar: Some(top_bar),
            side_bar,
            page,
            nav_bar: Some(nav_bar),
        });

        // Lay the Dialogs over the Whole Window====================================================
        let work = self.work.map(|is_paused| self.get_work_dialog(is_paused));
        let question = self.is_asking.then(|| self.get_dialog());
        get_dialog_layers(window, work.into_iter().chain(question).collect())
    }

    //==============================================================================================
    // Function Name: get_menu_bar
    //   Description: Show a menu with shortcuts and a menu choosing the theme.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_menu_bar(&self) -> Element<'_, Message> {
        let get_item = |label, keys, on_press, has_divider| MenuItem {
            label,
            keys: String::from(keys),
            on_press,
            has_divider,
        };
        let when_free = |message| (!self.is_asking && self.work.is_none()).then_some(message);
        let file = Menu {
            title: "File",
            items: vec![
                get_item("New", "Ctrl+N", when_free(Message::Restarted), false),
                get_item(
                    "Start…",
                    "Ctrl+D",
                    when_free(Message::DialogToggled(true)),
                    false,
                ),
                get_item("Export Results…", "Ctrl+Shift+E", None, true),
            ],
        };
        let get_theme =
            |theme, label| get_item(label, "", Some(Message::ThemeSelected(theme)), false);
        let view = Menu {
            title: "View",
            items: vec![
                get_theme(ThemeOption::Light, "Light Theme"),
                get_theme(ThemeOption::Dark, "Dark Theme"),
                get_theme(ThemeOption::System, "System Theme"),
            ],
        };
        get_menu_bar(vec![file, view])
    }

    //==============================================================================================
    // Function Name: get_dialog
    //   Description: Show a question on a card over the dimmed window.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_dialog(&self) -> Element<'_, Message> {
        let close = |label| Answer {
            label,
            on_press: Some(Message::DialogToggled(false)),
        };
        let answers = Answers {
            accept: Answer {
                label: "Continue",
                on_press: Some(Message::WorkStarted),
            },
            cancel: Some(close("Cancel")),
            other: Some(close("Not Now")),
        };
        get_message_dialog(
            "Start the Example?",
            String::from("The window behind waits until this card is closed."),
            answers,
        )
    }

    //==============================================================================================
    // Function Name: get_work_dialog
    //   Description: Show an operation which waits in its second stage since nothing is computed.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_work_dialog(&self, is_paused: bool) -> Element<'_, Message> {
        // Define the Stages with the Second One in Work============================================
        let now = if is_paused {
            StageState::Paused
        } else {
            StageState::Active
        };
        let stages: Vec<Stage<'_>> = [
            (StageState::Done, "Setup", ""),
            (now, "Load Balance", "Iteration 4"),
            (StageState::Waiting, "Coefficients", ""),
        ]
        .map(|(state, label, detail)| Stage {
            state,
            label,
            detail: String::from(detail),
        })
        .into();

        // Define the Status Whose Place Stays the Same While Paused================================
        let lines = vec![
            String::from("Iteration 4, Error 2.2e-5"),
            String::from("Pass 3, Last Error 4.1e-4"),
        ];
        let width = get_progress_width(&stages, &lines);
        let num_line = lines.len();
        let (label, status) = if is_paused {
            ("Resume", Status::Word("Paused"))
        } else {
            ("Pause", Status::Details(lines))
        };

        // Return the Dialog========================================================================
        get_progress_dialog(Progress {
            title: "Running the Example",
            width,
            stages,
            fraction: 0.46,
            elapsed: Duration::from_secs(8),
            status,
            num_line,
            answers: Some(Answers {
                accept: Answer {
                    label,
                    on_press: Some(Message::WorkPaused(!is_paused)),
                },
                cancel: Some(Answer {
                    label: "Cancel",
                    on_press: Some(Message::WorkCancelled),
                }),
                other: None,
            }),
        })
    }

    //==============================================================================================
    // Function Name: get_settings_page
    //   Description: Show the tiles choosing the theme on a page with one small card.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn get_settings_page(&self) -> Element<'_, Message> {
        let visual = |icon: Icon| {
            text(icon.unicode())
                .font(gudget::fonts::ICON)
                .size(40)
                .into()
        };
        let tiles = get_tile_selector(
            vec![
                (ThemeOption::Light, visual(Icon::Sun), "Light"),
                (ThemeOption::Dark, visual(Icon::Moon), "Dark"),
                (ThemeOption::System, visual(Icon::Monitor), "System"),
            ],
            self.theme,
            Message::ThemeSelected,
        );
        get_single_card_page("Theme", tiles)
    }

    //==============================================================================================
    // Function Name: get_geometry_page
    //   Description: Show every kind of form row beside a plot.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn get_geometry_page(&self) -> Element<'_, Message> {
        let radius = get_float_group_unit(
            FieldText {
                label: "Outer Radius:",
                hint: "Float",
                value: &self.radius_text,
            },
            Message::RadiusChanged,
            Message::RadiusSubmitted,
            UnitChoice {
                options: &LengthUnit::ALL[..],
                selected: Some(self.radius_unit),
                on_selected: Message::RadiusUnitSelected,
            },
        )
        .with_info(get_info_icon(
            "Outer Radius",
            vec![String::from("The radius of the outer edge of the pads.")],
        ));
        let pads = get_integer_group(
            FieldText {
                label: "Number of Pads:",
                hint: "Integer",
                value: &self.pads_text,
            },
            Message::PadsStepped(false),
            Message::PadsStepped(true),
            Message::PadsChanged,
            Message::PadsSubmitted,
        );
        let offset = get_float_group(
            FieldText {
                label: "Pivot Offset:",
                hint: "Float",
                value: &self.offset_text,
            },
            Message::OffsetChanged,
            Message::OffsetSubmitted,
        );
        let shape = get_dropdown_group(
            "Pad Shape:",
            &PadShape::ALL[..],
            Some(self.shape),
            Message::ShapeSelected,
        );
        let level = get_slider_group("Mesh Level:", (1, 8), self.level, Message::LevelChanged);
        let form = column![
            get_card_note("The rows below show every kind of input."),
            get_form(
                get_present_rows([
                    Some(radius),
                    Some(pads),
                    Some(shape),
                    (self.shape == PadShape::Sector).then_some(offset),
                    Some(level),
                ]),
                FORM_WIDE_ROW_SPACING,
            ),
        ]
        .spacing(FORM_GAP);

        // Define the Card Whose Title Has an Information Icon and a Reset Button===================
        let card = get_card_with_info_and_actions(
            "Pads",
            get_info_icon(
                "Pads",
                vec![String::from("An example of a card with an explanation.")],
            ),
            text("").into(),
            get_reset_button(
                ResetKind::Reset,
                Message::Pressed,
                "Return every value of this card to its default.",
            ),
            form.into(),
        );

        // Define the Card of Values That Cannot Be Edited==========================================
        let values = get_card(
            "Statistics",
            get_form(
                vec![
                    get_read_only_group("Pads:", &self.pads_text).into(),
                    FormItem::Aside {
                        control: get_centered_under_input(rule::vertical(1.5).into()),
                        height: FORM_GAP,
                    },
                    get_read_only_unit_row(
                        "Radius:",
                        &self.radius_text,
                        &LengthUnit::ALL[..],
                        self.radius_unit,
                        Message::RadiusUnitSelected,
                    )
                    .into(),
                ],
                FORM_ROW_SPACING,
            ),
        );
        let cards = get_form_column(vec![
            card.width(Length::Fill).into(),
            values.width(Length::Fill).into(),
        ]);
        get_page_row(cards, self.get_plot())
    }

    //==============================================================================================
    // Function Name: get_plot
    //   Description: Show an empty plot with the floating controls in its corners.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn get_plot(&self) -> Element<'_, Message> {
        let corner = |content: Element<'static, Message>, x: Alignment, y: Alignment| {
            container(content)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(PLOT_INSET)
                .align_x(x)
                .align_y(y)
        };
        let controls = Row::new()
            .push(get_pill_icon_button(
                Icon::Maximize,
                "Fit the model in the view.",
                Message::Pressed,
            ))
            .push(get_segmented_pill(
                &[(false, String::from("2D")), (true, String::from("3D"))],
                self.is_3d,
                Message::ViewSelected,
            ))
            .spacing(FORM_GAP);
        let toggle = get_pill_toggle(
            "Labels",
            self.is_on,
            "Show the labels of the plot.",
            Message::OnPressed,
        );
        let chips = row![
            get_note_stack(&["Averaged", "Scaled"]),
            get_legend_chip(LEGEND_COLOR, "Pad Surface"),
            get_compact_legend_chip(LEGEND_COLOR, "Pivot"),
        ]
        .spacing(FORM_GAP);
        let menu = get_corner_menu(
            &LengthUnit::ALL[..],
            self.radius_unit,
            Message::RadiusUnitSelected,
        );
        let plot = stack![
            container(text("Plot").style(get_accent_text_style)).center(Length::Fill),
            corner(toggle, Alignment::Start, Alignment::Start),
            corner(controls.into(), Alignment::End, Alignment::Start),
            corner(chips.into(), Alignment::Start, Alignment::End),
            corner(menu, Alignment::End, Alignment::End),
        ];
        get_plot_card(
            container(plot)
                .width(Length::Fixed(PLOT_SIDE))
                .height(Length::Fixed(PLOT_SIDE))
                .into(),
        )
        .into()
    }

    //==============================================================================================
    // Function Name: get_loads_page
    //   Description: Show a table of numbered rows beside a plot.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn get_loads_page(&self) -> Element<'_, Message> {
        let columns = ["Time [s]", "Load [N]"].map(|title| TableColumn {
            title: String::from(title),
            width: FORM_INPUT_WIDTH,
        });
        let rows = self
            .loads
            .iter()
            .enumerate()
            .map(|(index, load)| TableRow {
                cells: load
                    .iter()
                    .enumerate()
                    .map(|(slot, value)| {
                        get_text_box("Float", value)
                            .on_input(move |text| Message::LoadChanged(index, slot, text))
                            .into()
                    })
                    .collect(),
                is_selected: self.selected == Some(index),
                on_pressed: Message::LoadPressed(index),
                on_deleted: Message::LoadDeleted(index),
            })
            .collect();
        let card = get_card_with_actions(
            "Loads",
            get_undo_button(
                false,
                Message::Pressed,
                "Undo the last change to the table.",
            ),
            get_header_button(
                "Import…",
                "Read the loads from a file.",
                Some(Message::Pressed),
            ),
            get_numbered_table(&columns, rows, Message::LoadAdded),
        );
        get_page_row(
            get_form_column(vec![card.width(Length::Fill).into()]),
            self.get_plot(),
        )
    }

    //==============================================================================================
    // Function Name: get_controls_page
    //   Description: Show every kind of button on a page of centered cards.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn get_controls_page(&self) -> Element<'_, Message> {
        let buttons = row![
            get_primary_button("Primary", Some(Message::Pressed)),
            get_primary_button("Primary Off", None),
            get_quiet_button("Quiet", Some(Message::Pressed)),
            get_quiet_button("Quiet Off", None),
            get_toggle_button("Toggle", self.is_on, Message::OnPressed),
            get_quiet_button("Dialog…", Some(Message::DialogToggled(true))),
        ]
        .spacing(FORM_GAP);
        let card = get_card_with_actions(
            "Buttons",
            get_reset_button(ResetKind::Undo, Message::Pressed, "Clear this card."),
            get_eye_switch(
                self.is_shown,
                Message::ShownToggled,
                "Show the messages below.",
            ),
            get_centered(buttons.into()),
        );
        let mut cards = column![card.width(Length::Fill)].spacing(FORM_WIDE_ROW_SPACING);
        if self.is_shown {
            let messages = column![
                get_inline_message(
                    Severity::Danger,
                    String::from("This problem makes the result invalid."),
                ),
                get_inline_message(
                    Severity::Warning,
                    String::from("This problem makes the result unreliable."),
                ),
            ]
            .spacing(FORM_GAP);
            cards = cards.push(get_card("Messages", messages.into()).width(Length::Fill));
        }
        get_centered_page(cards, 2)
    }

    //==============================================================================================
    // Function Name: get_solver_page
    //   Description: Show the checkboxes and the main action.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn get_solver_page(&self) -> Element<'_, Message> {
        let options = column![
            get_checkbox("First Option", true, None),
            get_checkbox(
                "Second Option",
                self.is_second,
                Some(Message::SecondToggled),
            ),
        ];
        let content = row![
            get_primary_button("Run", Some(Message::Pressed))
                .padding(FORM_GAP)
                .width(100),
            options,
        ]
        .spacing(FORM_GAP * 4.0)
        .align_y(Alignment::Center);
        get_single_card_page("Solver", get_centered(content.into()))
    }

    //==============================================================================================
    // Function Name: get_outputs_page
    //   Description: Show a drawn plot alone with the menu of its color map in a corner.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_outputs_page(&self) -> Element<'_, Message> {
        let handle = self.image.clone().unwrap_or_else(empty_handle);
        let menu = get_corner_menu(
            &ColorMap::ALL[..],
            self.color_map,
            Message::ColorMapSelected,
        );
        let has_colors = matches!(
            self.plot,
            PlotKind::Heatmap | PlotKind::Categories | PlotKind::Graded
        );
        let plot = stack![AllocatedImage::new(handle).square()].push(has_colors.then(|| {
            container(menu)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(PLOT_INSET)
                .align_x(Alignment::End)
                .align_y(Alignment::End)
        }));
        container(get_plot_card(plot.into()))
            .center(Length::Fill)
            .into()
    }
}

//==================================================================================================
// Function Name: get_shortcut_message
//   Description: Get the message of a shortcut shown in the menu.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_shortcut_message(event: keyboard::Event) -> Option<Message> {
    let keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
        return None;
    };
    match key.as_ref() {
        keyboard::Key::Character("n") if modifiers.control() => Some(Message::Restarted),
        keyboard::Key::Character("d") if modifiers.control() => Some(Message::DialogToggled(true)),
        _ => None,
    }
}
