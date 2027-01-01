//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::{Element, Theme};

// Import the Icons=================================================================================
use gudget::Icon;

// Import the Choice between the Graphics Card and the Processor====================================
use gudget::model::render_backend::RenderBackend;

//==================================================================================================
// Options
//==================================================================================================
// Declare the Groups of the Examples===============================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    // Define the Page with Many Examples at Once===================================================
    Overview,

    // Define the Groups of the Essential Widgets===================================================
    Buttons,

    // Define the Examples Which Take an Input======================================================
    Inputs,

    // Define the Examples Which Lead through a Program=============================================
    Navigation,

    // Define the Examples Which Answer the User====================================================
    Feedback,

    // Define the Examples Which Arrange a Page=====================================================
    Layout,

    // Define the Groups with a Part of the Window of Their Own=====================================
    Plots,

    // Define the Examples in 3D====================================================================
    Models,
}

// Declare the Module the State and the Messages of Every Example===================================
macro_rules! declare_examples {
    (
        $($kind:ident, $module:ident, $group:ident, $icon:ident, $label:literal, $title:literal;)*
    ) => {
        $(pub mod $module;)*

        // Declare One Name per Example=============================================================
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Kind {
            $($kind,)*
        }

        impl Kind {
            pub const ALL: &[Self] = &[$(Self::$kind,)*];

            //======================================================================================
            // Function Name: get_group
            //   Description: Get the group of the example.
            //     Edit Date: Dec 30th, 2026.
            //======================================================================================
            pub fn get_group(self) -> Group {
                match self {
                    $(Self::$kind => Group::$group,)*
                }
            }

            //======================================================================================
            // Function Name: get_icon
            //   Description: Get the icon of the example.
            //     Edit Date: Dec 30th, 2026.
            //======================================================================================
            pub fn get_icon(self) -> Icon {
                match self {
                    $(Self::$kind => Icon::$icon,)*
                }
            }

            //======================================================================================
            // Function Name: get_label
            //   Description: Get the short name in a bar.
            //     Edit Date: Dec 30th, 2026.
            //======================================================================================
            pub fn get_label(self) -> &'static str {
                match self {
                    $(Self::$kind => $label,)*
                }
            }

            //======================================================================================
            // Function Name: get_title
            //   Description: Get the title over the example.
            //     Edit Date: Dec 30th, 2026.
            //======================================================================================
            pub fn get_title(self) -> &'static str {
                match self {
                    $(Self::$kind => $title,)*
                }
            }

            //======================================================================================
            // Function Name: get_source
            //   Description: Get the file that runs so the code shown is always the right one.
            //     Edit Date: Dec 30th, 2026.
            //======================================================================================
            pub fn get_source(self) -> &'static str {
                match self {
                    $(Self::$kind => {
                        include_str!(concat!("examples/", stringify!($module), ".rs"))
                    })*
                }
            }
        }

        // Declare the Messages of the Examples=====================================================
        #[derive(Debug, Clone)]
        pub enum Message {
            $($kind($module::Message),)*
        }

        // Declare the States of the Examples=======================================================
        #[derive(Default)]
        pub struct Examples {
            $(pub $module: $module::Example,)*
        }

        impl Examples {
            //======================================================================================
            // Function Name: update
            //   Description: Hand a message to its example.
            //     Edit Date: Dec 30th, 2026.
            //======================================================================================
            pub fn update(&mut self, message: Message) {
                match message {
                    $(Message::$kind(message) => self.$module.update(message),)*
                }
            }

            //======================================================================================
            // Function Name: view
            //   Description: Show an example.
            //     Edit Date: Dec 30th, 2026.
            //======================================================================================
            pub fn view(&self, kind: Kind) -> Element<'_, Message> {
                match kind {
                    $(Kind::$kind => self.$module.view().map(Message::$kind),)*
                }
            }
        }
    };
}

declare_examples! {
    Button, button, Buttons, MousePointerClick, "Buttons", "Buttons";
    Selection, selection, Buttons, ToggleRight, "Choices", "Checkbox, Radio and Switches";
    TextInput, text_input, Inputs, TextCursorInput, "Text", "Text Input";
    Dropdown, dropdown, Inputs, ChevronsUpDown, "Dropdown", "Dropdown List";
    Slider, slider, Inputs, SlidersHorizontal, "Slider", "Slider and Stepper";
    Date, date, Inputs, Calendar, "Date", "Date Picker";
    Color, color, Inputs, Palette, "Color", "Color Picker";
    Table, table, Inputs, Table, "Table", "Table";
    Navigation, navigation, Navigation, PanelBottom, "Bars", "Navigation Bars";
    Menu, menu, Navigation, SquareMenu, "Menu", "Menu Bar";
    MessageLine, message, Feedback, MessageSquare, "Messages", "Messages and Help";
    Dialog, dialog, Feedback, AppWindow, "Dialogs", "Dialogs";
    Progress, progress, Feedback, Loader, "Progress", "Progress Bar";
    Card, card, Layout, PanelsTopLeft, "Cards", "Cards";
    Tiles, tiles, Layout, LayoutGrid, "Tiles", "Tiles";
    Heatmap, heatmap, Plots, Grid3x3, "2D Heatmap", "2D Heatmap";
    LinePlot, line_plot, Plots, ChartLine, "1D Plot", "1D Plot";
    Scatter, scatter, Plots, ChartScatter, "Scatter", "Scatter Plot";
    Categories, categories, Plots, Layers, "Categories", "Categories";
    Gear, gear, Models, Cog, "Gear", "Gear";
    Wave, wave, Models, Waves, "Wave", "Wave";
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Examples {
    //==============================================================================================
    // Function Name: draw
    //   Description: Bring the plot or the model on the screen up to date.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub fn draw(&mut self, kind: Kind, theme: &Theme, backend: RenderBackend) {
        match kind {
            Kind::Heatmap => self.heatmap.draw(theme),
            Kind::LinePlot => self.line_plot.draw(theme),
            Kind::Scatter => self.scatter.draw(theme),
            Kind::Categories => self.categories.draw(theme),
            Kind::Gear => self.gear.draw(theme, backend),
            Kind::Wave => self.wave.draw(theme, backend),
            _ => {}
        }
    }
}
