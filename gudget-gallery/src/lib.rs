//! The gallery of Gudget: every widget beside its code, and a made-up program that uses them all.

//==================================================================================================
// Declaration
//==================================================================================================
// Declare the Examples with Their Code and the Program Made of Them================================
pub mod code;
pub mod examples;
pub mod program;

// Declare the Plots and the 3D Models==============================================================
pub mod model;
pub mod plots;

//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::text::Span;
use iced::widget::{Column, center, container, responsive, rich_text, row, scrollable, text};
use iced::{Element, Length, Subscription, Task, Theme, clipboard, theme::Mode};

// Import the Theme and the Icons===================================================================
use gudget::Icon;
use gudget::theme::ThemeOption;

// Import the Bars the Cards and the Frame==========================================================
use gudget::bar::{get_nav_bar, get_side_bar, get_top_bar};
use gudget::button::get_header_button;
use gudget::card::{get_card, get_card_with_actions, get_plot_card, get_thin_scrollbar};
use gudget::dialog::get_dialog_layers;
use gudget::page::{Frame, get_frame};
use gudget::style::{get_card_style, get_scrollbar_style};

// Import the Choice between the Graphics Card and the Processor====================================
use gudget::model::render_backend::get_render_backend;

// Import the Examples and the Program==============================================================
use crate::code::{CODE_FONT, get_clean_source, get_spans};
use crate::examples::{Examples, Group, Kind};
use crate::program::Program;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Gap between Two Cards and around Them=================================================
const GAP: f32 = 16.0;

// Define the Size of the Code and the Height of Its Lines==========================================
const CODE_SIZE: f32 = 13.5;
const CODE_LINE_HEIGHT: f32 = 1.45;

// Define the Padding around the Program in Its Card================================================
const PROGRAM_PADDING: f32 = 10.0;

// Define the Narrowest Pages with Three and with Two Columns of Cards==============================
const THREE_COLUMNS_WIDTH: f32 = 1360.0;
const TWO_COLUMNS_WIDTH: f32 = 920.0;

// Define the Examples in Each Column of the Overview===============================================
const OVERVIEW: [&[Kind]; 3] = [
    &[Kind::Button, Kind::TextInput, Kind::Table, Kind::Progress],
    &[
        Kind::Dropdown,
        Kind::Slider,
        Kind::Date,
        Kind::Color,
        Kind::Navigation,
    ],
    &[Kind::Selection, Kind::MessageLine, Kind::Tiles, Kind::Menu],
];

//==================================================================================================
// Options
//==================================================================================================
// Declare the Main Parts of the Gallery============================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    // Define the Part with the Essential Widgets===================================================
    Essentials,

    // Define the Part with the Plots===============================================================
    Plots,

    // Define the Part with the 3D Models===========================================================
    Models,

    // Define the Part with a Full Program==========================================================
    Program,
}

//==================================================================================================
// State
//==================================================================================================
// Declare the Page Shown and the States of the Examples============================================
pub struct Gallery {
    // Define the Theme and the Mode of the System==================================================
    pub theme: ThemeOption,

    // Define the Theme of the System===============================================================
    pub system_mode: Mode,

    // Define the Part the Group and the Example Shown==============================================
    pub part: Part,

    // Define the Chosen Group of Examples==========================================================
    pub group: Group,

    // Define the Chosen Example====================================================================
    pub kind: Kind,

    // Define the Examples and the Program==========================================================
    pub examples: Examples,

    // Define the State of the Full Program=========================================================
    pub program: Program,

    // Define the Colored Code of the Example It Was Made For=======================================
    pub code: Option<(Kind, Theme, Vec<Span<'static, ()>>)>,
}

impl Default for Gallery {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            theme: ThemeOption::System,
            system_mode: Mode::None,
            part: Part::Essentials,
            group: Group::Overview,
            kind: Kind::Button,
            examples: Examples::default(),
            program: Program::default(),
            code: None,
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Messages of the System============================================================
    SystemModeChanged(Mode),

    // Define the Message for the Name of the Graphics Card=========================================
    GraphicsReceived(iced::system::Information),

    // Define the Messages of the Bars==============================================================
    PartSelected(Part),

    // Define the Message for the Side Bar==========================================================
    GroupSelected(Group),

    // Define the Message for the Tab Bar===========================================================
    KindSelected(Kind),

    // Define the Message Which Copies the Code=====================================================
    CodeCopied,

    // Define the Messages of the Examples and of the Program=======================================
    ExampleChanged(examples::Message),

    // Define the Message for the Full Program======================================================
    ProgramChanged(program::Message),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Gallery {
    //==============================================================================================
    // Update Logic
    //==============================================================================================
    pub fn update(&mut self, message: Message) -> Task<Message> {
        let mut task = Task::none();
        match message {
            Message::SystemModeChanged(mode) => {
                self.system_mode = mode;
                self.program
                    .update(program::Message::SystemModeChanged(mode));
            }
            Message::GraphicsReceived(information) => {
                self.program.model.backend = get_render_backend(
                    &information.graphics_backend,
                    &information.graphics_adapter,
                    None,
                );
            }
            Message::PartSelected(part) => self.open(match part {
                Part::Essentials => Group::Overview,
                Part::Plots => Group::Plots,
                Part::Models => Group::Models,
                Part::Program => {
                    self.part = part;
                    return task;
                }
            }),
            Message::GroupSelected(group) => self.open(group),
            Message::KindSelected(kind) => self.kind = kind,
            Message::CodeCopied => {
                task = clipboard::write(get_clean_source(self.kind.get_source()));
            }
            Message::ExampleChanged(message) => {
                self.examples.update(message);
                self.set_theme(self.examples.tiles.theme);
            }
            Message::ProgramChanged(message) => {
                self.program.update(message);
                self.set_theme(self.program.theme);
            }
        }
        self.refresh();
        task
    }

    //==============================================================================================
    // Function Name: open
    //   Description: Open a group at its first example.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn open(&mut self, group: Group) {
        self.group = group;
        self.part = match group {
            Group::Plots => Part::Plots,
            Group::Models => Part::Models,
            _ => Part::Essentials,
        };
        if let Some(kind) = Kind::ALL.iter().find(|kind| kind.get_group() == group) {
            self.kind = *kind;
        }
    }

    //==============================================================================================
    // Function Name: set_theme
    //   Description: Give the whole window the theme chosen in an example or in the program.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn set_theme(&mut self, theme: ThemeOption) {
        if theme != self.theme {
            self.theme = theme;
            self.examples.tiles.theme = theme;
            self.program.update(program::Message::ThemeSelected(theme));
        }
    }

    //==============================================================================================
    // Function Name: refresh
    //   Description: Draw the plot and color the code on the screen again when they change.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn refresh(&mut self) {
        if self.part == Part::Program {
            self.program.draw();
            return;
        }
        if self.group == Group::Overview {
            return;
        }
        let (kind, theme) = (self.kind, self.theme());
        self.examples.draw(kind, &theme, self.program.model.backend);
        let is_colored = |(other, drawn, _): &(Kind, Theme, _)| *other == kind && *drawn == theme;
        if !self.code.as_ref().is_some_and(is_colored) {
            let spans = get_spans(&get_clean_source(kind.get_source()), &theme);
            self.code = Some((kind, theme, spans));
        }
    }

    //==============================================================================================
    // Theme Logic
    //==============================================================================================
    pub fn theme(&self) -> Theme {
        self.theme
            .resolve_with(self.program.accent, self.system_mode)
    }

    //==============================================================================================
    // Subscription Logic
    //==============================================================================================
    pub fn subscription(&self) -> Subscription<Message> {
        let modes = iced::system::theme_changes().map(Message::SystemModeChanged);
        if self.part == Part::Program {
            let program = self.program.subscription().map(Message::ProgramChanged);
            Subscription::batch([modes, program])
        } else {
            modes
        }
    }

    //==============================================================================================
    // View Logic
    //==============================================================================================
    pub fn view(&self) -> Element<'_, Message> {
        // Define the Bar at the Bottom=============================================================
        let nav_bar = get_nav_bar(
            &[
                (Part::Essentials, Icon::Component, "Essentials"),
                (Part::Plots, Icon::ChartLine, "Plots"),
                (Part::Models, Icon::Box, "3D View"),
                (Part::Program, Icon::AppWindow, "Full Program"),
            ],
            self.part,
            Message::PartSelected,
        );

        // List the Examples of a Group in the Sidebar or at the Top================================
        let kinds: Vec<_> = Kind::ALL
            .iter()
            .filter(|kind| kind.get_group() == self.group)
            .map(|kind| (*kind, kind.get_icon(), kind.get_label()))
            .collect();
        let top_bar = match self.part {
            Part::Essentials => Some(get_top_bar(
                &[
                    (Group::Overview, Icon::LayoutGrid, "Overview"),
                    (Group::Buttons, Icon::MousePointerClick, "Buttons"),
                    (Group::Inputs, Icon::TextCursorInput, "Inputs"),
                    (Group::Navigation, Icon::PanelBottom, "Navigation"),
                    (Group::Feedback, Icon::MessageSquare, "Feedback"),
                    (Group::Layout, Icon::PanelsTopLeft, "Layout"),
                ],
                self.group,
                Message::GroupSelected,
            )),
            Part::Plots | Part::Models => {
                Some(get_top_bar(&kinds, self.kind, Message::KindSelected))
            }
            Part::Program => None,
        };
        let has_side_bar = self.part == Part::Essentials && self.group != Group::Overview;
        let side_bar = has_side_bar.then(|| get_side_bar(&kinds, self.kind, Message::KindSelected));

        // Define the Page==========================================================================
        let page = match (self.part, self.group) {
            (Part::Program, _) => self.get_program_page(),
            (_, Group::Overview) => self.get_overview_page(),
            _ => self.get_example_page(),
        };
        let window = get_frame(Frame {
            menu_bar: None,
            top_bar,
            side_bar,
            page,
            nav_bar: Some(nav_bar),
        });

        // Lay the Dialog of Its Example over the Whole Window======================================
        let dialog = (self.part == Part::Essentials && self.kind == Kind::Dialog)
            .then(|| self.examples.dialog.get_dialog())
            .flatten()
            .map(|dialog| {
                dialog
                    .map(examples::Message::Dialog)
                    .map(Message::ExampleChanged)
            });
        get_dialog_layers(window, dialog.into_iter().collect())
    }

    //==============================================================================================
    // Function Name: get_example
    //   Description: Show an example whose messages come back to the gallery.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_example(&self, kind: Kind) -> Element<'_, Message> {
        self.examples.view(kind).map(Message::ExampleChanged)
    }

    //==============================================================================================
    // Function Name: get_overview_page
    //   Description: Show the essential widgets on cards in as many columns as have room.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_overview_page(&self) -> Element<'_, Message> {
        responsive(|size| {
            // Move the Cards of a Column That Has No Room under the Others=========================
            let count = if size.width >= THREE_COLUMNS_WIDTH {
                3
            } else if size.width >= TWO_COLUMNS_WIDTH {
                2
            } else {
                1
            };
            let mut columns: [Vec<Kind>; 3] = OVERVIEW.map(<[Kind]>::to_vec);
            for (place, kind) in columns[count..].concat().into_iter().enumerate() {
                columns[place % count].push(kind);
            }
            columns[count..].iter_mut().for_each(Vec::clear);

            // Place the Cards of Each Column under Each Other======================================
            let columns = columns.into_iter().take(count).map(|kinds| {
                let cards = kinds.into_iter().map(|kind| {
                    get_card(kind.get_title(), self.get_example(kind))
                        .width(Length::Fill)
                        .into()
                });
                Column::with_children(cards)
                    .spacing(GAP)
                    .width(Length::Fill)
                    .into()
            });
            let columns = iced::widget::Row::with_children(columns)
                .spacing(GAP)
                .padding(GAP);
            scrollable(columns)
                .direction(get_thin_scrollbar())
                .style(get_scrollbar_style)
                .into()
        })
        .into()
    }

    //==============================================================================================
    // Function Name: get_example_page
    //   Description: Show an example beside the code that draws it.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_example_page(&self) -> Element<'_, Message> {
        let example = self.get_example(self.kind);
        let example = if self.part == Part::Essentials {
            get_card(self.kind.get_title(), center(example).into()).width(Length::Fill)
        } else {
            get_plot_card(example)
        };

        // Scroll Long Code in Both Directions======================================================
        let spans = self
            .code
            .as_ref()
            .map_or(&[][..], |(_, _, spans)| spans.as_slice());
        let code = rich_text(spans)
            .font(CODE_FONT)
            .size(CODE_SIZE)
            .line_height(CODE_LINE_HEIGHT)
            .wrapping(text::Wrapping::None);
        let bar = scrollable::Scrollbar::default();
        let code = scrollable(code)
            .direction(scrollable::Direction::Both {
                vertical: bar,
                horizontal: bar,
            })
            .width(Length::Fill)
            .height(Length::Fill)
            .style(get_scrollbar_style);
        let copy = get_header_button(
            "Copy",
            "Copy the code of this example.",
            Some(Message::CodeCopied),
        );
        let code = get_card_with_actions("Code", text("").into(), copy, code.into());
        container(
            row![
                example.height(Length::Fill),
                code.width(Length::Fill).height(Length::Fill),
            ]
            .spacing(GAP),
        )
        .padding(GAP)
        .into()
    }

    //==============================================================================================
    // Function Name: get_program_page
    //   Description: Show the made-up program as a window of its own.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_program_page(&self) -> Element<'_, Message> {
        let window = container(self.program.view().map(Message::ProgramChanged))
            .style(|theme| gudget::theme::get_window_color(theme).into());
        container(
            container(window)
                .padding(PROGRAM_PADDING)
                .style(get_card_style),
        )
        .padding(GAP)
        .into()
    }
}
