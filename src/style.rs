//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{button, container, pick_list, scrollable, text, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector, border};

// Import the Accent of Selected Labels from the Theme Module=======================================
use crate::theme::get_accent_text;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Corner Radius of the Tabs the Sidebar Buttons and the Tiles===========================
const NAV_RADIUS: f32 = 8.0;

// Define the Inset of the Tabs from the Edges of Their Bar=========================================
pub const BAR_INSET: f32 = 4.0;

// Define the Gap between Two Tabs of a Bar=========================================================
pub const BAR_SPACING: f32 = 4.0;

// Define the Corner Radius of the Text Boxes the Dropdowns and the Steppers========================
const CONTROL_RADIUS: f32 = 6.0;

// Define the Width of the Border of the Text Boxes the Dropdowns and the Steppers==================
pub const CONTROL_BORDER_WIDTH: f32 = 1.0;

// Define the Width of a Scrollbar and of Its Scroller==============================================
pub const SCROLLBAR_WIDTH: f32 = 6.0;

// Define the Opacity of the Accent behind a Selected Label in Each Theme===========================
const LIGHT_TINT_OPACITY: f32 = 0.12;
const DARK_TINT_OPACITY: f32 = 0.24;

// Define the Share of the Tint behind a Hovered Label==============================================
const HOVER_TINT_SHARE: f32 = 0.5;

// Define the Opacity of the Text of a Label Not Selected===========================================
const MUTED_TEXT_OPACITY: f32 = 0.72;

// Define the Opacity of a Text beside a Main One and of an Item That Cannot Be Chosen==============
const QUIET_TEXT_OPACITY: f32 = 0.65;
const DIMMED_TEXT_OPACITY: f32 = 0.35;

// Define the Shadow under an Open Menu=============================================================
const MENU_SHADOW: Shadow = Shadow {
    color: Color::from_rgba(0.0, 0.0, 0.0, 0.18),
    offset: Vector::new(0.0, 4.0),
    blur_radius: 14.0,
};

// Define the Width of the Border of a Tile=========================================================
const TILE_BORDER_WIDTH: f32 = 1.0;
const ACTIVE_TILE_BORDER_WIDTH: f32 = 1.5;

//==================================================================================================
// Function Name: get_tint
//   Description: Get the accent at the opacity of a selected label scaled by a share.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
fn get_tint(theme: &Theme, share: f32) -> Color {
    let palette = theme.extended_palette();
    let opacity = if palette.is_dark {
        DARK_TINT_OPACITY
    } else {
        LIGHT_TINT_OPACITY
    };
    palette.primary.base.color.scale_alpha(opacity * share)
}

//==================================================================================================
// Function Name: get_muted_text
//   Description: Get the text color of a label that is not selected.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
fn get_muted_text(theme: &Theme) -> Color {
    theme.palette().text.scale_alpha(MUTED_TEXT_OPACITY)
}

//==================================================================================================
// Function Name: get_bar_style
//   Description: Get the style of a tab bar or the sidebar as a strip in the card surface.
//     Edit Date: Dec 4th, 2026.
//==================================================================================================
pub fn get_bar_style(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(theme.palette().background)),
        ..container::Style::default()
    }
}

//==================================================================================================
// Function Name: get_nav_button_style
//   Description: Get the style of a sidebar button tinted when selected and plain otherwise.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
pub fn get_nav_button_style(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        // Tint the Selected Button and Half Tint a Hovered One=====================================
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let (background, text_color) = match (is_active, hovered) {
            (true, _) => (get_tint(theme, 1.0), get_accent_text(theme)),
            (false, true) => (get_tint(theme, HOVER_TINT_SHARE), theme.palette().text),
            (false, false) => (Color::TRANSPARENT, get_muted_text(theme)),
        };

        // Return the Style with Rounded Corners and No Border======================================
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: border::rounded(NAV_RADIUS),
            ..button::Style::default()
        }
    }
}

//==================================================================================================
// Function Name: get_tile_style
//   Description: Get the style of a tile outlined when idle and tinted with the accent when chosen.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
pub fn get_tile_style(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        // Share the Fill and the Text with the Sidebar Buttons=====================================
        let base = get_nav_button_style(is_active)(theme, status);

        // Outline the Tile in the Accent When Chosen and in the Divider Color Otherwise============
        let palette = theme.extended_palette();
        let (color, width) = if is_active {
            (palette.primary.base.color, ACTIVE_TILE_BORDER_WIDTH)
        } else {
            (palette.background.strong.color, TILE_BORDER_WIDTH)
        };
        button::Style {
            border: Border {
                color,
                width,
                radius: NAV_RADIUS.into(),
            },
            ..base
        }
    }
}

//==================================================================================================
// Function Name: get_control_border
//   Description: Get the border every text box dropdown and stepper of a form shares.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
fn get_control_border(theme: &Theme) -> Border {
    Border {
        color: theme.extended_palette().background.strong.color,
        width: CONTROL_BORDER_WIDTH,
        radius: CONTROL_RADIUS.into(),
    }
}

//==================================================================================================
// Function Name: get_control_border_color
//   Description: Get the border color of a control darker on hover and in the accent on focus.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
fn get_control_border_color(theme: &Theme, is_hovered: bool, is_focused: bool) -> Color {
    let palette = theme.extended_palette();
    if is_focused {
        palette.primary.strong.color
    } else if is_hovered {
        palette.background.strongest.color
    } else {
        palette.background.strong.color
    }
}

//==================================================================================================
// Function Name: get_text_box_style
//   Description: Get the style of a text box on the card surface with the shared border.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
pub fn get_text_box_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    // Keep the Colors of Iced and Give the Border of the Other Controls============================
    let style = text_input::default(theme, status);
    let color = get_control_border_color(
        theme,
        matches!(status, text_input::Status::Hovered),
        matches!(status, text_input::Status::Focused { .. }),
    );
    text_input::Style {
        border: Border {
            color,
            ..get_control_border(theme)
        },
        ..style
    }
}

//==================================================================================================
// Function Name: get_dropdown_style
//   Description: Get the style of a dropdown with the border of a text box in every state.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
pub fn get_dropdown_style(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let palette = theme.extended_palette();

    // Darken the Border on Hover and Outline It in the Accent While Open===========================
    let border = get_control_border(theme);
    let color = get_control_border_color(
        theme,
        matches!(status, pick_list::Status::Hovered),
        matches!(status, pick_list::Status::Opened { .. }),
    );

    // Return the Style on the Card Surface=========================================================
    pick_list::Style {
        text_color: palette.background.base.text,
        placeholder_color: palette.secondary.base.color,
        handle_color: get_muted_text(theme),
        background: Background::Color(palette.background.base.color),
        border: Border { color, ..border },
    }
}

//==================================================================================================
// Function Name: get_toggle_button_style
//   Description: Get the style of a button tinted while on and outlined like a text box while off.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
pub fn get_toggle_button_style(is_on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = theme.extended_palette();
        let border = get_control_border(theme);

        // Tint the Button While On and Fill It Lightly on Hover While Off==========================
        let (background, text_color, color) = match (is_on, status) {
            (_, button::Status::Disabled) => (
                palette.background.weak.color,
                get_muted_text(theme),
                border.color,
            ),
            (true, _) => (
                get_tint(theme, 1.0),
                get_accent_text(theme),
                palette.primary.base.color,
            ),
            (false, button::Status::Hovered) => (
                palette.background.weak.color,
                palette.background.weak.text,
                border.color,
            ),
            (false, button::Status::Pressed) => (
                palette.background.strong.color,
                palette.background.strong.text,
                border.color,
            ),
            (false, button::Status::Active) => (
                palette.background.base.color,
                palette.background.base.text,
                border.color,
            ),
        };

        // Return the Style with the Border of the Other Controls===================================
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border { color, ..border },
            ..button::Style::default()
        }
    }
}

//==================================================================================================
// Function Name: get_quiet_button_style
//   Description: Get the style of a secondary action outlined like a text box.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
pub fn get_quiet_button_style(theme: &Theme, status: button::Status) -> button::Style {
    get_toggle_button_style(false)(theme, status)
}

//==================================================================================================
// Function Name: get_stepper_frame_style
//   Description: Get the style of the frame that joins the minus and the plus buttons.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
pub fn get_stepper_frame_style(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(theme.palette().background)),
        border: get_control_border(theme),
        ..container::Style::default()
    }
}

//==================================================================================================
// Function Name: get_stepper_style
//   Description: Get the style of the minus or the plus half of a stepper filled only on hover.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
pub fn get_stepper_style(is_first: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = theme.extended_palette();

        // Fill the Half under the Cursor and Fade the Sign When Disabled===========================
        let (background, text_color) = match status {
            button::Status::Hovered => {
                (palette.background.weak.color, palette.background.weak.text)
            }
            button::Status::Pressed => (
                palette.background.strong.color,
                palette.background.strong.text,
            ),
            button::Status::Disabled => (Color::TRANSPARENT, get_muted_text(theme)),
            button::Status::Active => (Color::TRANSPARENT, palette.background.base.text),
        };

        // Round Only the Outer Corners So the Fill Stays inside the Frame==========================
        let inner = CONTROL_RADIUS - CONTROL_BORDER_WIDTH;
        let radius = if is_first {
            border::Radius::default().left(inner)
        } else {
            border::Radius::default().right(inner)
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                radius,
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

//==================================================================================================
// Function Name: get_scrollbar_style
//   Description: Get the style of a thin scrollbar without a rail that darkens on hover.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
pub fn get_scrollbar_style(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let palette = theme.extended_palette();

    // Darken the Scroller While the Cursor Is over the Scrollbar or Dragging It====================
    let active = match status {
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered,
            ..
        } => is_vertical_scrollbar_hovered,
        scrollable::Status::Dragged {
            is_vertical_scrollbar_dragged,
            ..
        } => is_vertical_scrollbar_dragged,
        scrollable::Status::Active { .. } => false,
    };
    let color = if active {
        palette.background.strongest.color
    } else {
        palette.background.strong.color
    };

    // Return the Style with a Rounded Scroller on No Rail==========================================
    let rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: Background::Color(color),
            border: border::rounded(SCROLLBAR_WIDTH / 2.0),
        },
    };
    scrollable::Style {
        vertical_rail: rail,
        horizontal_rail: rail,
        ..scrollable::default(theme, status)
    }
}

//==================================================================================================
// Function Name: get_menu_style
//   Description: Get the style of the card behind the items of an open menu.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_menu_style(theme: &Theme) -> container::Style {
    container::Style {
        border: Border {
            radius: NAV_RADIUS.into(),
            ..get_control_border(theme)
        },
        shadow: MENU_SHADOW,
        ..get_bar_style(theme)
    }
}

//==================================================================================================
// Function Name: get_menu_item_style
//   Description: Get the style of a menu item half tinted on hover and dimmed when disabled.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_menu_item_style(theme: &Theme, status: button::Status) -> button::Style {
    let text = theme.palette().text;
    button::Style {
        text_color: if status == button::Status::Disabled {
            text.scale_alpha(DIMMED_TEXT_OPACITY)
        } else {
            text
        },
        border: border::rounded(CONTROL_RADIUS),
        ..get_nav_button_style(false)(theme, status)
    }
}

//==================================================================================================
// Function Name: get_menu_keys_style
//   Description: Get the style of the shortcut of a menu item dimmed with its label.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_menu_keys_style(is_enabled: bool) -> impl Fn(&Theme) -> text::Style {
    let opacity = if is_enabled {
        QUIET_TEXT_OPACITY
    } else {
        DIMMED_TEXT_OPACITY
    };
    move |theme| text::Style {
        color: Some(theme.palette().text.scale_alpha(opacity)),
    }
}

//==================================================================================================
// Function Name: get_accent_text_style
//   Description: Get the style of a caption in the accent readable on the cards of a theme.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
pub fn get_accent_text_style(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(get_accent_text(theme)),
    }
}

//==================================================================================================
// Function Name: get_quiet_text_style
//   Description: Get the style of a detail beside a main text or of what is still to come.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_quiet_text_style(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.palette().text.scale_alpha(QUIET_TEXT_OPACITY)),
    }
}

//==================================================================================================
// Function Name: get_accent_icon_style
//   Description: Get the style of an icon marking what happens now.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_accent_icon_style(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.palette().primary),
    }
}
