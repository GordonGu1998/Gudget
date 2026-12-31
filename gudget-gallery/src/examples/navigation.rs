//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::{Element, border};
use iced::widget::{center, container, text};

// Import the Bars and the Frame Joining Them=======================================================
use gudget::Icon;
use gudget::bar::{get_nav_bar, get_side_bar, get_top_bar};
use gudget::page::{Frame, get_frame};
use gudget::theme::get_window_color;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Height of the Small Window============================================================
const WINDOW_HEIGHT: f32 = 300.0;

//==================================================================================================
// Options
//==================================================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    // Define the First Page========================================================================
    Home,

    // Define the Page with the Plots===============================================================
    Plots,

    // Define the Page with the Models==============================================================
    Models,
}

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Page Chosen in the Top Bar========================================================
    pub part: Page,

    // Define the Page Chosen in the Side Bar=======================================================
    pub group: Page,

    // Define the Page Chosen in the Tab Bar========================================================
    pub page: Page,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            part: Page::Home,
            group: Page::Plots,
            page: Page::Home,
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Top Bar===========================================================
    PartSelected(Page),

    // Define the Message for the Side Bar==========================================================
    GroupSelected(Page),

    // Define the Message for the Tab Bar===========================================================
    PageSelected(Page),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::PartSelected(page) => self.part = page,
            Message::GroupSelected(page) => self.group = page,
            Message::PageSelected(page) => self.page = page,
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let items = [
            (Page::Home, Icon::House, "Home"),
            (Page::Plots, Icon::ChartLine, "Plots"),
            (Page::Models, Icon::Box, "Models"),
        ];

        // Leave Out Any Bar the Program Does Not Need==============================================
        let window = get_frame(Frame {
            menu_bar: None,
            top_bar: Some(get_top_bar(&items, self.group, Message::GroupSelected)),
            side_bar: Some(get_side_bar(&items, self.page, Message::PageSelected)),
            page: center(text("Your Page")).into(),
            nav_bar: Some(get_nav_bar(&items, self.part, Message::PartSelected)),
        });
        container(window)
            .height(WINDOW_HEIGHT)
            .padding(1)
            .style(|theme| container::Style {
                border: border::width(1).color(theme.palette().text.scale_alpha(0.2)),
                ..get_window_color(theme).into()
            })
            .into()
    }
}
