//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Standard Library======================================================
use std::f64::consts::TAU;
use std::fmt::{self, Display};
use std::sync::Arc;
use std::time::Duration;

// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;
use iced::widget::{column, container, responsive, row, rule, stack, text};
use iced::{Alignment, Element, Length, Subscription, keyboard};

// Import the Theme and the Icons===================================================================
use gudget::Icon;
use gudget::theme::{Accent, ThemeOption};

// Import the Bars and the Pages====================================================================
use gudget::bar::{get_nav_bar, get_side_bar, get_top_bar};
use gudget::menu::{Menu, MenuItem, get_menu_bar};
use gudget::page::{Frame, get_centered_page, get_frame, get_page_row, get_single_card_page};

// Import the Buttons and the Cards=================================================================
use gudget::button::{
    ResetKind, get_header_button, get_primary_button, get_reset_button, get_undo_button,
};
use gudget::card::{
    get_card, get_card_with_actions, get_card_with_info_and_actions, get_form_column, get_plot_card,
};

// Import the Dialogs===============================================================================
use gudget::dialog::{
    Answer, Answers, Progress, Stage, StageState, Status, get_dialog_layers, get_message_dialog,
    get_progress_dialog, get_progress_width,
};

// Import the Rows of a Form========================================================================
use gudget::form::{
    FORM_GAP, FORM_INPUT_WIDTH, FORM_ROW_SPACING, FORM_TEXT_SIZE, FORM_WIDE_ROW_SPACING, FieldText,
    FormItem, UnitChoice, get_card_note, get_centered_under_input, get_checkbox,
    get_dropdown_group, get_float_group, get_float_group_unit, get_form, get_integer_group,
    get_present_rows, get_read_only_group, get_read_only_unit_row, get_slider_group, get_text_box,
};

// Import the Texts of Numbers======================================================================
use gudget::entry::{
    get_rounded_text, get_unit_text, validate_fraction, validate_integer_input,
    validate_positive_float,
};

// Import the Messages the Pills the Tables and the Tiles===========================================
use gudget::help::{Severity, get_info_icon, get_inline_message};
use gudget::overlay::get_overlay;
use gudget::pill::{
    get_compact_legend_chip, get_corner_menu, get_legend_chip, get_note_stack, get_pill_toggle,
};
use gudget::table::{TableColumn, TableRow, get_numbered_table};
use gudget::tile::get_tile_selector;

// Import the Color Maps and the Image of a Plot====================================================
use gudget_plot::allocated_image::AllocatedImage;
use gudget_plot::chart::empty_handle;
use gudget_plot::colormap::ColorMap;

// Import the 3D View===============================================================================
use gudget_model::highlight::Highlights;
use gudget_model::mesh::Mesh3D;
use gudget_model::model_view::{ModelView, ViewParts};
use gudget_model::viewport::ViewportEvent;

// Import the Plots the 3D Models and the Unit of the Examples======================================
use crate::examples::text_input::LengthUnit;
use crate::model::{GearShape, ModelMessage, ModelPage, PICKED_COLOR, get_display, get_gear};
use crate::plots::{PlotKind, get_plot_handle};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Gap between the Floating Controls and the Edge of the Plot============================
const PLOT_INSET: f32 = 10.0;

// Define the Depth of the Teeth at the Start as a Part of the Radius===============================
const DEPTH: f64 = 0.167;

// Define the Fewest and the Most Teeth and the Smallest and the Largest Width in Millimeters=======
const TEETH_RANGE: (u32, u32) = (6, 60);
const WIDTH_RANGE: (u8, u8) = (4, 40);

// Define the Limits Which Bring a Message==========================================================
const FEW_TEETH: u32 = 12;
const LARGE_DEPTH: f64 = 0.5;

// Define the Color of the Legend===================================================================
const LEGEND_COLOR: [u8; 3] = [90, 190, 210];

//==================================================================================================
// Options
//==================================================================================================
// Declare the Main Parts of the Program============================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    // Define the Part with the Settings============================================================
    Settings,

    // Define the Part with the Inputs==============================================================
    Inputs,

    // Define the Part with the Outputs=============================================================
    Outputs,
}

// Declare the Domains of the Inputs================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    // Define the Pages of the Gear=================================================================
    Gear,

    // Define the Page of the Run===================================================================
    Run,
}

// Declare the Pages of the Gear====================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    // Define the Page with the Shape of the Gear===================================================
    Geometry,

    // Define the Page with the Loads===============================================================
    Loads,
}

// Declare the Kinds of the Rim=====================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rim {
    // Define the Rim with Teeth====================================================================
    Teeth,

    // Define the Rim without Teeth=================================================================
    Smooth,
}

impl Rim {
    pub const ALL: [Self; 2] = [Self::Teeth, Self::Smooth];
}

impl Display for Rim {
    //==============================================================================================
    // Function Name: fmt
    //   Description: Write the name of the kind.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Teeth => "With Teeth",
            Self::Smooth => "Smooth",
        })
    }
}

//==================================================================================================
// State
//==================================================================================================
// Declare the Numbers of the Gear in Meters with Their Texts=======================================
pub struct GearForm {
    // Define the Confirmed Radius==================================================================
    pub radius: f64,

    // Define the Text in the Box of the Radius=====================================================
    pub radius_text: String,

    // Define the Confirmed Number of Teeth=========================================================
    pub teeth: u32,

    // Define the Text in the Box of the Teeth======================================================
    pub teeth_text: String,

    // Define the Confirmed Depth===================================================================
    pub depth: f64,

    // Define the Text in the Box of the Depth======================================================
    pub depth_text: String,

    // Define the Width Set by the Slider===========================================================
    pub width: u8,

    // Define the Shape of the Rim==================================================================
    pub rim: Rim,

    // Define the Unit of the Lengths and the Distance between Two Teeth============================
    pub unit: LengthUnit,

    // Define the Calculated Pitch==================================================================
    pub pitch_text: String,
}

impl Default for GearForm {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        let shape = GearShape::default();
        let mut form = Self {
            radius: shape.radius,
            radius_text: String::new(),
            teeth: shape.num_tooth,
            teeth_text: shape.num_tooth.to_string(),
            depth: DEPTH,
            depth_text: get_unit_text(DEPTH, 1.0),
            width: 16,
            rim: Rim::Teeth,
            unit: LengthUnit::Millimeter,
            pitch_text: String::new(),
        };
        form.radius_text = get_unit_text(form.radius, form.unit.to_si());
        form.count_pitch();
        form
    }
}

impl GearForm {
    //==============================================================================================
    // Function Name: count_pitch
    //   Description: Write the distance between two teeth along the outer edge.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn count_pitch(&mut self) {
        let pitch = TAU * self.radius / f64::from(self.teeth);
        self.pitch_text = get_rounded_text(pitch, self.unit.to_si());
    }

    //==============================================================================================
    // Function Name: get_shape
    //   Description: Get the measures of the gear to draw.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_shape(&self) -> GearShape {
        GearShape {
            num_tooth: self.teeth,
            radius: self.radius,
            depth: match self.rim {
                Rim::Teeth => self.depth,
                Rim::Smooth => 0.0,
            },
            width: f64::from(self.width) * 1e-3,
        }
    }
}

// Declare the Selections and the Texts of the Program==============================================
pub struct Program {
    // Define the Theme with Its Accent and the Mode of the System==================================
    pub theme: ThemeOption,

    // Define the Accent Color======================================================================
    pub accent: Accent,

    // Define the Theme of the System===============================================================
    pub system_mode: iced::theme::Mode,

    // Define the Selected Bars=====================================================================
    pub part: Part,

    // Define the Chosen Group of Pages=============================================================
    pub domain: Domain,

    // Define the Chosen Page=======================================================================
    pub page: Page,

    // Define the Form of the Gear the Mesh Made from It and the View Turned with the Mouse=========
    pub form: GearForm,

    // Define the Gear with the Shape It Is Built From==============================================
    pub gear: Option<(GearShape, Arc<Mesh3D>)>,

    // Define the View of the Gear==================================================================
    pub gear_view: ModelView,

    // Define the Picked Face of the Gear===========================================================
    pub picked: Option<u32>,

    // Define Whether the Axes Are Shown============================================================
    pub has_axes: bool,

    // Define the Rows of the Table with the Selected One and the Rows before the Last Change=======
    pub loads: Vec<[String; 2]>,

    // Define the Loads before They Were Cleared====================================================
    pub loads_before: Option<Vec<[String; 2]>>,

    // Define the Pressed Row of the Loads==========================================================
    pub selected: Option<usize>,

    // Define the Choices of a Run and Whether the Operation in Work Is Paused======================
    pub is_fine: bool,

    // Define Whether the Question Is Open==========================================================
    pub is_asking: bool,

    // Define the Work and Whether It Is Paused=====================================================
    pub work: Option<bool>,

    // Define the Plot of the Outputs with Its Color Map and the Image Drawn When They Change=======
    pub plot: PlotKind,

    // Define the Chosen Color Map==================================================================
    pub color_map: ColorMap,

    // Define the Picture of the Result=============================================================
    pub image: Option<Handle>,

    // Define the Page of the 3D Models=============================================================
    pub model: ModelPage,
}

impl Default for Program {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        let loads = [["0.000", "500.000"], ["1.000", "750.000"]];
        Self {
            theme: ThemeOption::System,
            accent: Accent::Blue,
            system_mode: iced::theme::Mode::None,
            part: Part::Inputs,
            domain: Domain::Gear,
            page: Page::Geometry,
            form: GearForm::default(),
            gear: None,
            gear_view: ModelView::default(),
            picked: None,
            has_axes: true,
            loads: loads.map(|load| load.map(String::from)).to_vec(),
            loads_before: None,
            selected: Some(0),
            is_fine: false,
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

    // Define the Message for the Accent Color======================================================
    AccentSelected(Accent),

    // Define the Message for the Theme of the System===============================================
    SystemModeChanged(iced::theme::Mode),

    // Define the Message of the Menu Which Restarts the Program====================================
    Restarted,

    // Define the Messages of the Bars==============================================================
    PartSelected(Part),

    // Define the Message for the Side Bar==========================================================
    DomainSelected(Domain),

    // Define the Message for the Tab Bar===========================================================
    PageSelected(Page),

    // Define the Messages of the Form==============================================================
    RadiusChanged(String),

    // Define the Message for the Confirmed Radius==================================================
    RadiusSubmitted,

    // Define the Message for the Unit of the Lengths===============================================
    UnitSelected(LengthUnit),

    // Define the Message for the Typed Number of Teeth=============================================
    TeethChanged(String),

    // Define the Message for the Confirmed Number of Teeth=========================================
    TeethSubmitted,

    // Define the Message for the Buttons of the Stepper============================================
    TeethStepped(bool),

    // Define the Message for the Typed Depth=======================================================
    DepthChanged(String),

    // Define the Message for the Confirmed Depth===================================================
    DepthSubmitted,

    // Define the Message for the Shape of the Rim==================================================
    RimSelected(Rim),

    // Define the Message for the Slider of the Width===============================================
    WidthChanged(u8),

    // Define the Message for the Reset Button======================================================
    GearReset,

    // Define the Messages of the View of the Gear==================================================
    ViewportChanged(ViewportEvent),

    // Define the Message for the Fit Button========================================================
    FitPressed,

    // Define the Message for the Axes Button=======================================================
    AxesPressed,

    // Define the Messages of the Table=============================================================
    LoadChanged(usize, usize, String),

    // Define the Message for a Pressed Load========================================================
    LoadPressed(usize),

    // Define the Message for a Deleted Load========================================================
    LoadDeleted(usize),

    // Define the Message for an Added Load=========================================================
    LoadAdded,

    // Define the Message for the Clear Button======================================================
    LoadsCleared,

    // Define the Message for the Undo Button=======================================================
    LoadsUndone,

    // Define the Messages of a Run=================================================================
    FineToggled(bool),

    // Define the Message for the Question==========================================================
    DialogToggled(bool),

    // Define the Message for the Start of the Work=================================================
    WorkStarted,

    // Define the Message for the Pause of the Work=================================================
    WorkPaused(bool),

    // Define the Message for the End of the Work===================================================
    WorkCancelled,

    // Define the Messages of the Plots=============================================================
    PlotSelected(PlotKind),

    // Define the Message for the Color Map=========================================================
    ColorMapSelected(ColorMap),

    // Define the Message for the 3D Model==========================================================
    ModelChanged(ModelMessage),

    // Define the Message of a Tab Which Is Open Already============================================
    Pressed,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Program {
    //==============================================================================================
    // Update Logic
    //==============================================================================================
    pub fn update(&mut self, message: Message) {
        // Remember What the Plot on the Screen Was Drawn With======================================
        let key = (self.plot, self.color_map, self.theme());
        match message {
            Message::ThemeSelected(theme) => self.theme = theme,
            Message::AccentSelected(accent) => self.accent = accent,
            Message::SystemModeChanged(mode) => self.system_mode = mode,
            Message::Restarted => {
                let backend = self.model.backend;
                *self = Self {
                    theme: self.theme,
                    accent: self.accent,
                    system_mode: self.system_mode,
                    ..Self::default()
                };
                self.model.backend = backend;
            }
            Message::PartSelected(part) => self.part = part,
            Message::DomainSelected(domain) => self.domain = domain,
            Message::PageSelected(page) => self.page = page,

            // Color the Face under a Click=========================================================
            Message::ViewportChanged(ViewportEvent::Clicked {
                x,
                y,
                aspect,
                height,
            }) => self.picked = self.gear_view.pick_face((x, y), (aspect, height)),
            Message::ViewportChanged(event) => self.gear_view.update(event),
            Message::FitPressed => self.gear_view.fit(),
            Message::AxesPressed => self.has_axes = !self.has_axes,

            // Hand the Messages of a Run On========================================================
            Message::FineToggled(is_fine) => self.is_fine = is_fine,
            Message::DialogToggled(is_asking) => self.is_asking = is_asking,
            Message::WorkStarted => (self.is_asking, self.work) = (false, Some(false)),
            Message::WorkPaused(is_paused) => self.work = Some(is_paused),
            Message::WorkCancelled => self.work = None,
            Message::PlotSelected(plot) => self.plot = plot,
            Message::ColorMapSelected(color_map) => self.color_map = color_map,
            Message::ModelChanged(message) => self.model.update(message),
            Message::Pressed => {}

            // Hand the Rest to the Form and to the Table===========================================
            message => {
                self.update_form(&message);
                self.update_loads(message);
            }
        }
        if key != (self.plot, self.color_map, self.theme()) {
            self.image = None;
        }
        self.draw();
    }

    //==============================================================================================
    // Function Name: update_form
    //   Description: Take the changes of the gear.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn update_form(&mut self, message: &Message) {
        let form = &mut self.form;
        let unit = form.unit.to_si();
        match message {
            Message::RadiusChanged(text) => form.radius_text.clone_from(text),
            Message::RadiusSubmitted => {
                (form.radius, form.radius_text) = validate_positive_float(
                    &form.radius_text,
                    form.radius,
                    |value| value * unit,
                    |value| value / unit,
                );
            }
            Message::UnitSelected(unit) => {
                form.unit = *unit;
                form.radius_text = get_unit_text(form.radius, unit.to_si());
            }
            Message::TeethChanged(text) => form.teeth_text.clone_from(text),
            Message::TeethSubmitted => {
                let (fewest, most) = TEETH_RANGE;
                (form.teeth, form.teeth_text) =
                    validate_integer_input(&form.teeth_text, form.teeth, fewest, most);
            }
            Message::TeethStepped(is_up) => {
                let teeth = if *is_up {
                    form.teeth + 1
                } else {
                    form.teeth - 1
                };
                form.teeth = teeth.clamp(TEETH_RANGE.0, TEETH_RANGE.1);
                form.teeth_text = form.teeth.to_string();
            }
            Message::DepthChanged(text) => form.depth_text.clone_from(text),
            Message::DepthSubmitted => {
                (form.depth, form.depth_text) = validate_fraction(&form.depth_text, form.depth);
            }
            Message::RimSelected(rim) => form.rim = *rim,
            Message::WidthChanged(width) => form.width = *width,
            Message::GearReset => *form = GearForm::default(),
            _ => return,
        }
        form.count_pitch();
    }

    //==============================================================================================
    // Function Name: update_loads
    //   Description: Take the changes of the table and keep the rows before the last one.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn update_loads(&mut self, message: Message) {
        let before = self.loads.clone();
        match message {
            Message::LoadPressed(index) => {
                self.selected = Some(index);
                return;
            }
            Message::LoadsUndone => {
                if let Some(loads) = self.loads_before.take() {
                    self.loads = loads;
                }
                return;
            }
            Message::LoadChanged(index, slot, text) => self.loads[index][slot] = text,
            Message::LoadDeleted(index) => {
                self.loads.remove(index);
                self.selected = None;
            }
            Message::LoadAdded => self.loads.push(Default::default()),
            Message::LoadsCleared => {
                self.loads.clear();
                self.selected = None;
            }
            _ => return,
        }
        self.loads_before = Some(before);
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the gear or the plot on the screen again only when it changes.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub fn draw(&mut self) {
        let theme = self.theme();
        match (self.part, self.domain, self.plot) {
            (Part::Inputs, Domain::Gear, _) => {
                let shape = self.form.get_shape();
                let gear = match &self.gear {
                    Some((drawn, gear)) if *drawn == shape => Arc::clone(gear),
                    _ => Arc::new(get_gear(shape)),
                };
                self.gear_view.set_highlights(Highlights {
                    faces: self
                        .picked
                        .map(|face| (face, PICKED_COLOR))
                        .into_iter()
                        .collect(),
                    ..Highlights::default()
                });
                self.gear_view
                    .show(0, &gear, get_display(&theme, self.model.backend));
                self.gear = Some((shape, gear));
            }
            (Part::Outputs, _, PlotKind::Model) => self.model.sync(&theme),
            (Part::Outputs, _, plot) if self.image.is_none() => {
                self.image = Some(get_plot_handle(plot, self.color_map, &theme));
            }
            _ => {}
        }
    }

    //==============================================================================================
    // Theme Logic
    //==============================================================================================
    pub fn theme(&self) -> iced::Theme {
        self.theme.resolve_with(self.accent, self.system_mode)
    }

    //==============================================================================================
    // Subscription Logic
    //==============================================================================================
    pub fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().filter_map(get_shortcut_message)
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
                    (Domain::Gear, Icon::Cog, "Gear"),
                    (Domain::Run, Icon::Play, "Run"),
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

        // Define the Sidebar of the Gear===========================================================
        let side_bar = (self.part == Part::Inputs && self.domain == Domain::Gear).then(|| {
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
            (_, Domain::Gear, Page::Geometry) => self.get_geometry_page(),
            (_, Domain::Gear, Page::Loads) => self.get_loads_page(),
            (_, Domain::Run, _) => self.get_run_page(),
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
    //   Description: Show a menu with shortcuts and a menu choosing the theme and the accent.
    //     Edit Date: Dec 31st, 2026.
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
                    "Run…",
                    "Ctrl+D",
                    when_free(Message::DialogToggled(true)),
                    false,
                ),
                get_item("Export Results…", "Ctrl+Shift+E", None, true),
            ],
        };
        let get_theme =
            |theme, label| get_item(label, "", Some(Message::ThemeSelected(theme)), false);
        let get_accent = |accent, label, has_divider| {
            get_item(
                label,
                "",
                Some(Message::AccentSelected(accent)),
                has_divider,
            )
        };
        let view = Menu {
            title: "View",
            items: vec![
                get_theme(ThemeOption::Light, "Light Theme"),
                get_theme(ThemeOption::Dark, "Dark Theme"),
                get_theme(ThemeOption::System, "System Theme"),
                get_accent(Accent::Blue, "Blue Accent", true),
                get_accent(Accent::Purple, "Purple Accent", false),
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
            "Draw the Gear?",
            String::from("The window behind waits until this card is closed."),
            answers,
        )
    }

    //==============================================================================================
    // Function Name: get_work_dialog
    //   Description: Show an operation which waits in its second stage until it is cancelled.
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
            (StageState::Done, "Mesh", ""),
            (now, "Colors", "Step 4 of 9"),
            (StageState::Waiting, "Picture", ""),
        ]
        .map(|(state, label, detail)| Stage {
            state,
            label,
            detail: String::from(detail),
        })
        .into();

        // Define the Status Whose Place Stays the Same While Paused================================
        let lines = vec![
            String::from("120 of 260 triangles"),
            String::from("3 of 8 colors"),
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
            title: "Drawing the Gear",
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
    //   Description: Show the form of the gear beside its model.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_geometry_page(&self) -> Element<'_, Message> {
        let gear = &self.form;
        let radius = get_float_group_unit(
            FieldText {
                label: "Outer Radius:",
                hint: "Float",
                value: &gear.radius_text,
            },
            Message::RadiusChanged,
            Message::RadiusSubmitted,
            UnitChoice {
                options: &LengthUnit::ALL[..],
                selected: Some(gear.unit),
                on_selected: Message::UnitSelected,
            },
        )
        .with_info(get_info_icon(
            "Outer Radius",
            vec![String::from("The distance from the axis to the tips.")],
        ));
        let rim = get_dropdown_group("Rim:", &Rim::ALL[..], Some(gear.rim), Message::RimSelected);
        let teeth = get_integer_group(
            FieldText {
                label: "Number of Teeth:",
                hint: "Integer",
                value: &gear.teeth_text,
            },
            Message::TeethStepped(false),
            Message::TeethStepped(true),
            Message::TeethChanged,
            Message::TeethSubmitted,
        );
        let depth = get_float_group(
            FieldText {
                label: "Tooth Depth:",
                hint: "Float",
                value: &gear.depth_text,
            },
            Message::DepthChanged,
            Message::DepthSubmitted,
        )
        .with_info(get_info_icon(
            "Tooth Depth",
            vec![String::from("The depth as a share of the outer radius.")],
        ));
        let width = get_slider_group("Width:", WIDTH_RANGE, gear.width, Message::WidthChanged);

        // Show the Rows of the Teeth Only While There Are Some=====================================
        let has_teeth = gear.rim == Rim::Teeth;
        let form = column![
            get_card_note("The model follows every change."),
            get_form(
                get_present_rows([
                    Some(radius),
                    Some(rim),
                    has_teeth.then_some(teeth),
                    has_teeth.then_some(depth),
                    Some(width),
                ]),
                FORM_WIDE_ROW_SPACING,
            ),
        ]
        .spacing(FORM_GAP);

        // Define the Card Whose Title Has an Information Icon and a Reset Button===================
        let card = get_card_with_info_and_actions(
            "Gear",
            get_info_icon(
                "Gear",
                vec![String::from("A wheel with teeth along its rim.")],
            ),
            text("").into(),
            get_reset_button(
                ResetKind::Reset,
                Message::GearReset,
                "Return every value of this card to its default.",
            ),
            form.into(),
        );

        // Define the Card of Values That Cannot Be Edited==========================================
        let values = get_card(
            "Pitch",
            get_form(
                vec![
                    get_read_only_group("Teeth:", &gear.teeth_text).into(),
                    FormItem::Aside {
                        control: get_centered_under_input(rule::vertical(1.5).into()),
                        height: FORM_GAP,
                    },
                    get_read_only_unit_row(
                        "Distance:",
                        &gear.pitch_text,
                        &LengthUnit::ALL[..],
                        gear.unit,
                        Message::UnitSelected,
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
        get_page_row(cards, self.get_model())
    }

    //==============================================================================================
    // Function Name: get_model
    //   Description: Show the gear with controls and a legend in its corners.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_model(&self) -> Element<'_, Message> {
        let toggle = get_pill_toggle(
            "Axes",
            self.has_axes,
            "Show the directions of the axes.",
            Message::AxesPressed,
        );
        let model = self.gear_view.get_view(
            Message::ViewportChanged,
            ViewParts {
                title: String::new(),
                on_fit: Some(Message::FitPressed),
                has_help: true,
                has_axes: self.has_axes,
                pick: true,
                left: Some(toggle),
            },
        );

        // Show the Note and the Legend Only Where They Leave the Controls Free=====================
        let chips = responsive(|size| {
            let note =
                (size.width >= NOTE_VIEW_WIDTH).then(|| get_note_stack(&["Steel", "One Piece"]));
            let legend = (size.width >= LEGEND_VIEW_WIDTH)
                .then(|| get_legend_chip(PICKED_COLOR, "Picked Face"));
            let chips = row![note, legend]
                .spacing(FORM_GAP)
                .align_y(Alignment::Center);
            get_overlay(
                Element::<'_, Message>::from(chips),
                Alignment::End,
                Alignment::Start,
            )
            .into()
        });
        get_plot_card(stack![model, chips].into()).into()
    }

    //==============================================================================================
    // Function Name: get_loads_page
    //   Description: Show a table of numbered rows beside the gear.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_loads_page(&self) -> Element<'_, Message> {
        let columns = ["Time [s]", "Load [N]"].map(|title| TableColumn {
            title: String::from(title),
            width: FORM_INPUT_WIDTH,
        });
        let rows = self.loads.iter().enumerate().map(|(index, load)| {
            let cells = load.iter().enumerate().map(|(slot, value)| {
                get_text_box("Float", value)
                    .on_input(move |text| Message::LoadChanged(index, slot, text))
                    .into()
            });
            TableRow {
                cells: cells.collect(),
                is_selected: self.selected == Some(index),
                on_pressed: Message::LoadPressed(index),
                on_deleted: Message::LoadDeleted(index),
            }
        });
        let card = get_card_with_actions(
            "Loads",
            get_undo_button(
                self.loads_before.is_some(),
                Message::LoadsUndone,
                "Undo the last change to the table.",
            ),
            get_header_button(
                "Clear",
                "Remove every row.",
                (!self.loads.is_empty()).then_some(Message::LoadsCleared),
            ),
            get_numbered_table(&columns, rows.collect(), Message::LoadAdded),
        );
        get_page_row(
            get_form_column(vec![card.width(Length::Fill).into()]),
            self.get_model(),
        )
    }

    //==============================================================================================
    // Function Name: get_run_page
    //   Description: Show the main action above the messages about the gear.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_run_page(&self) -> Element<'_, Message> {
        let options = column![
            get_checkbox("Colors", true, None),
            get_checkbox("Fine Mesh", self.is_fine, Some(Message::FineToggled)),
        ];
        let content = row![
            get_primary_button("Run…", Some(Message::DialogToggled(true))),
            options,
            get_compact_legend_chip(LEGEND_COLOR, "Ready"),
        ]
        .spacing(FORM_GAP * 4.0)
        .align_y(Alignment::Center);

        // Tell What Is Unusual in the Gear=========================================================
        let few = (self.form.teeth < FEW_TEETH).then(|| {
            get_inline_message(Severity::Warning, String::from("The gear has few teeth."))
        });
        let deep = (self.form.depth > LARGE_DEPTH).then(|| {
            get_inline_message(
                Severity::Danger,
                String::from("The teeth are deeper than half of the radius."),
            )
        });
        let is_good = few.is_none() && deep.is_none();
        let messages = column![]
            .push(few)
            .push(deep)
            .push(is_good.then(|| text("Nothing to report.").size(FORM_TEXT_SIZE)))
            .spacing(FORM_GAP);
        let cards = column![
            get_card("Drawing", content.into()).width(Length::Fill),
            get_card("Checks", messages.into()).width(Length::Fill),
        ]
        .spacing(FORM_WIDE_ROW_SPACING);
        get_centered_page(cards, 2)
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

// Define the Narrowest 3D Views with the Note and with the Legend==================================
const NOTE_VIEW_WIDTH: f32 = 400.0;
const LEGEND_VIEW_WIDTH: f32 = 250.0;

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
