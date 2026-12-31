//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::overlay::menu;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{
    button, container, pick_list, progress_bar, radio, rule, scrollable, text, text_editor,
    text_input, toggler,
};
use iced::{Background, Border, Color, Shadow, Theme, Vector, border, color};

// Import the Accent of Selected Labels from the Theme Module=======================================
use crate::theme::get_accent_text;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Corner Radius of the Tabs the Sidebar Buttons and the Tiles===========================
const NAV_RADIUS: f32 = 8.0;

// Define the Inset of the Tabs from the Edges of Their Bar=========================================
/// Gap between a tab and the edges of its bar.
pub const BAR_INSET: f32 = 4.0;

// Define the Gap between Two Tabs of a Bar=========================================================
/// Gap between two tabs.
pub const BAR_SPACING: f32 = 4.0;

// Define the Corner Radius of the Text Boxes the Dropdowns and the Steppers========================
pub(crate) const CONTROL_RADIUS: f32 = 8.0;

// Define the Width of the Border of the Text Boxes the Dropdowns and the Steppers==================
/// Width of the border of text boxes, dropdowns and steppers.
pub const CONTROL_BORDER_WIDTH: f32 = 1.0;

// Define the Width of a Scrollbar and of Its Scroller==============================================
/// Width of a scrollbar.
pub const SCROLLBAR_WIDTH: f32 = 6.0;

// Define the Gap between a Column of Cards and Its Scrollbar=======================================
const SCROLLBAR_GAP: f32 = 10.0;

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

// Define the Corner Radius the Outline and the Shadow of a Card====================================
const CARD_RADIUS: f32 = 14.0;
const CARD_BORDER_OPACITY: f32 = 0.08;
const CARD_DIVIDER_OPACITY: f32 = 0.10;
const LIGHT_CARD_SHADOW: Shadow = Shadow {
    color: Color::from_rgba(0.0, 0.0, 0.0, 0.07),
    offset: Vector::new(0.0, 2.0),
    blur_radius: 10.0,
};
const DARK_CARD_SHADOW: Shadow = Shadow {
    color: Color::from_rgba(0.0, 0.0, 0.0, 0.30),
    ..LIGHT_CARD_SHADOW
};

// Define the Share of the Accent Left in the Main Button under the Mouse===========================
const HOVER_SHADE: f32 = 0.86;

// Define the Opacities of a Control That Cannot Be Used and of a Value That Cannot Be Edited=======
const OFF_FILL_OPACITY: f32 = 0.07;
const OFF_TEXT_OPACITY: f32 = 0.45;
const FIXED_FILL_OPACITY: f32 = 0.05;
const FIXED_BORDER_OPACITY: f32 = 0.06;
const FIXED_TEXT_OPACITY: f32 = 0.70;

// Define the Track of a Switch with Segments and the Margin around Its Segments====================
const TRACK_SHARE: f32 = 0.09;
pub(crate) const TRACK_PADDING: f32 = 2.0;
const TRACK_RADIUS: f32 = CONTROL_RADIUS + TRACK_PADDING;

// Define the Fill of the Raised Segment in Each Theme and Its Shadow===============================
const LIGHT_SEGMENT: Color = Color::WHITE;
const DARK_SEGMENT: Color = color!(0x4A4C54);
pub(crate) const SEGMENT_SHADOW: Shadow = Shadow {
    color: Color::from_rgba(0.0, 0.0, 0.0, 0.20),
    offset: Vector::new(0.0, 1.0),
    blur_radius: 3.0,
};

// Define the Radius of the Ends of a Progress Bar==================================================
const PROGRESS_RADIUS: f32 = 5.0;

// Define the Shadow under a Button Floating over a Plot============================================
const FLOAT_SHADOW: Shadow = Shadow {
    color: Color::from_rgba(0.0, 0.0, 0.0, 0.10),
    offset: Vector::new(0.0, 1.0),
    blur_radius: 4.0,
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
/// The style of a bar, for a `container`.
pub fn get_bar_style(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(theme.palette().background)),
        ..container::Style::default()
    }
}

//==================================================================================================
// Function Name: get_card_style
//   Description: Get the style of a card raised a little above the window.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of a card, for a `container`.
pub fn get_card_style(theme: &Theme) -> container::Style {
    container::Style {
        border: Border {
            color: theme.palette().text.scale_alpha(CARD_BORDER_OPACITY),
            width: CONTROL_BORDER_WIDTH,
            radius: CARD_RADIUS.into(),
        },
        shadow: if theme.extended_palette().is_dark {
            DARK_CARD_SHADOW
        } else {
            LIGHT_CARD_SHADOW
        },
        ..get_bar_style(theme)
    }
}

//==================================================================================================
// Function Name: get_divider_style
//   Description: Get the style of the line between the title and the content of a card.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of the line under the title of a card, for a `rule`.
pub fn get_divider_style(theme: &Theme) -> rule::Style {
    rule::Style {
        color: theme.palette().text.scale_alpha(CARD_DIVIDER_OPACITY),
        ..rule::default(theme)
    }
}

//==================================================================================================
// Function Name: get_nav_button_style
//   Description: Get the style of a sidebar button tinted when selected and plain otherwise.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// The style of a tab or a sidebar button, tinted while it is active.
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
/// The style of a tile, tinted with the accent color while it is chosen.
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
// Function Name: get_sign_border
//   Description: Get the border a sign draws over the one of its text box.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub(crate) fn get_sign_border(color: Color) -> Border {
    Border {
        color,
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
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of a text box.
pub fn get_text_box_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    // Fade the Box of a Value That Cannot Be Edited into the Card==================================
    let style = text_input::default(theme, status);
    if status == text_input::Status::Disabled {
        let text = theme.palette().text;
        return text_input::Style {
            background: Background::Color(text.scale_alpha(FIXED_FILL_OPACITY)),
            border: Border {
                color: text.scale_alpha(FIXED_BORDER_OPACITY),
                ..get_control_border(theme)
            },
            value: text.scale_alpha(FIXED_TEXT_OPACITY),
            ..style
        };
    }

    // Keep the Colors of Iced and Give the Border of the Other Controls============================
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
fn get_dropdown_style(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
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
// Function Name: get_closed_dropdown_style
//   Description: Get the style of a dropdown in a box which the popover draws.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub(crate) fn get_closed_dropdown_style(
    theme: &Theme,
    status: pick_list::Status,
) -> pick_list::Style {
    pick_list::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        ..get_dropdown_style(theme, status)
    }
}

//==================================================================================================
// Function Name: get_toggle_button_style
//   Description: Get the style of a button tinted while on and outlined like a text box while off.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of an outlined button that stays tinted while it is on.
pub fn get_toggle_button_style(is_on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = theme.extended_palette();
        let border = get_control_border(theme);

        // Tint the Button While On and Fill It Lightly on Hover While Off==========================
        let (background, text_color, color) = match (is_on, status) {
            (_, button::Status::Disabled) => (
                Color::TRANSPARENT,
                theme.palette().text.scale_alpha(OFF_TEXT_OPACITY),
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
/// The style of the outlined button for any other action.
pub fn get_quiet_button_style(theme: &Theme, status: button::Status) -> button::Style {
    get_toggle_button_style(false)(theme, status)
}

//==================================================================================================
// Function Name: get_primary_button_style
//   Description: Get the style of the main action darker under the mouse and gray when disabled.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// The style of the solid button for the main action.
pub fn get_primary_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        border: border::rounded(CONTROL_RADIUS),
        ..button::primary(theme, status)
    };
    let palette = theme.palette();
    match status {
        button::Status::Active | button::Status::Pressed => base,

        // Darken the Fill So the White Label Stays Readable========================================
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(Color {
                r: palette.primary.r * HOVER_SHADE,
                g: palette.primary.g * HOVER_SHADE,
                b: palette.primary.b * HOVER_SHADE,
                ..palette.primary
            })),
            ..base
        },
        button::Status::Disabled => button::Style {
            background: Some(Background::Color(
                palette.text.scale_alpha(OFF_FILL_OPACITY),
            )),
            text_color: palette.text.scale_alpha(OFF_TEXT_OPACITY),
            ..base
        },
    }
}

//==================================================================================================
// Function Name: get_track_style
//   Description: Get the style of the sunken track behind the segments of a switch.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of the track behind the segments of a switch, for a `container`.
pub fn get_track_style(theme: &Theme) -> container::Style {
    // Mix the Surface with the Text to Cover What Is behind the Switch=============================
    let (surface, text) = (theme.palette().background, theme.palette().text);
    let mix = |from: f32, to: f32| from + (to - from) * TRACK_SHARE;
    let track = Color::from_rgb(
        mix(surface.r, text.r),
        mix(surface.g, text.g),
        mix(surface.b, text.b),
    );
    container::Style {
        background: Some(Background::Color(track)),
        border: border::rounded(TRACK_RADIUS),
        ..container::Style::default()
    }
}

//==================================================================================================
// Function Name: get_segment_style
//   Description: Get the style of a segment raised above its track when chosen and flat otherwise.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of a segment of a switch, raised while it is active.
pub fn get_segment_style(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let base = button::Style {
            border: border::rounded(CONTROL_RADIUS),
            ..button::Style::default()
        };
        if is_active {
            let fill = if theme.extended_palette().is_dark {
                DARK_SEGMENT
            } else {
                LIGHT_SEGMENT
            };
            return button::Style {
                background: Some(Background::Color(fill)),
                text_color: theme.palette().text,
                shadow: SEGMENT_SHADOW,
                ..base
            };
        }
        let is_hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let fill = theme.palette().text.scale_alpha(FIXED_FILL_OPACITY);
        button::Style {
            background: is_hovered.then_some(Background::Color(fill)),
            text_color: get_muted_text(theme),
            ..base
        }
    }
}

//==================================================================================================
// Function Name: get_float_button_style
//   Description: Get the style of a button floating over a plot with a soft shadow.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of a button that floats over a plot.
pub fn get_float_button_style(is_on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| button::Style {
        shadow: FLOAT_SHADOW,
        ..get_toggle_button_style(is_on)(theme, status)
    }
}

//==================================================================================================
// Function Name: get_stepper_frame_style
//   Description: Get the style of the frame that joins the minus and the plus buttons.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// The style of the frame around a minus and a plus button, for a `container`.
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
/// The style of the minus button, or of the plus button when `is_first` is false.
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
// Function Name: get_thin_scrollbar
//   Description: Get the thin vertical scrollbar of a column of cards set apart from the cards.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// The thin vertical scrollbar of a column of cards.
///
/// Use it with [`get_scrollbar_style`].
pub fn get_thin_scrollbar() -> Direction {
    Direction::Vertical(
        Scrollbar::new()
            .width(SCROLLBAR_WIDTH)
            .scroller_width(SCROLLBAR_WIDTH)
            .spacing(SCROLLBAR_GAP),
    )
}

//==================================================================================================
// Function Name: get_scrollbar_style
//   Description: Get the style of a thin scrollbar without a rail that darkens on hover.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// The style of a thin scrollbar, for a `scrollable`.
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
/// The style of an open menu, for a `container`.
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
/// The style of an item of a menu.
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
// Function Name: get_list_item_style
//   Description: Get the style of an option of an open list tinted when it is the chosen one.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub(crate) fn get_list_item_style(
    is_chosen: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if is_chosen {
            get_nav_button_style(true)(theme, status)
        } else {
            get_menu_item_style(theme, status)
        }
    }
}

//==================================================================================================
// Function Name: get_search_list_style
//   Description: Get the style of the open list of a search in the colors of a menu.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub(crate) fn get_search_list_style(theme: &Theme) -> menu::Style {
    let card = get_menu_style(theme);
    menu::Style {
        background: Background::Color(theme.palette().background),
        border: card.border,
        text_color: theme.palette().text,
        selected_text_color: get_accent_text(theme),
        selected_background: Background::Color(get_tint(theme, 1.0)),
        shadow: card.shadow,
    }
}

//==================================================================================================
// Function Name: get_menu_keys_style
//   Description: Get the style of the shortcut of a menu item dimmed with its label.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of the keyboard shortcut of a menu item, for a `text`.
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
/// The style of a text in the accent color.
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
/// The style of a detail in gray, still readable on a card.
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
/// The style of an icon in the accent color.
pub fn get_accent_icon_style(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.palette().primary),
    }
}

//==================================================================================================
// Function Name: get_progress_style
//   Description: Get the style of a progress bar with round ends.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of a progress bar.
pub fn get_progress_style(theme: &Theme) -> progress_bar::Style {
    progress_bar::Style {
        border: border::rounded(PROGRESS_RADIUS),
        ..progress_bar::primary(theme)
    }
}

//==================================================================================================
// Function Name: get_radio_style
//   Description: Get the style of a radio button with the border of the other controls.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of a radio button.
pub fn get_radio_style(theme: &Theme, status: radio::Status) -> radio::Style {
    let accent = theme.extended_palette().primary.base.color;
    let (is_chosen, is_hovered) = match status {
        radio::Status::Active { is_selected } => (is_selected, false),
        radio::Status::Hovered { is_selected } => (is_selected, true),
    };
    radio::Style {
        background: Background::Color(if is_hovered && !is_chosen {
            get_tint(theme, HOVER_TINT_SHARE)
        } else {
            theme.palette().background
        }),
        dot_color: accent,
        border_width: if is_chosen {
            ACTIVE_TILE_BORDER_WIDTH
        } else {
            CONTROL_BORDER_WIDTH
        },
        border_color: if is_chosen {
            accent
        } else {
            get_control_border_color(theme, is_hovered, false)
        },
        text_color: None,
    }
}

//==================================================================================================
// Function Name: get_switch_style
//   Description: Get the style of a switch with a white knob on the accent while on.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of a switch, for a `toggler`.
pub fn get_switch_style(theme: &Theme, status: toggler::Status) -> toggler::Style {
    let palette = theme.extended_palette();
    let get_track = |is_on: bool, is_hovered: bool| match (is_on, is_hovered) {
        (true, true) => palette.primary.strong.color,
        (true, false) => palette.primary.base.color,
        (false, true) => palette.background.strongest.color,
        (false, false) => palette.background.strong.color,
    };
    let (track, opacity) = match status {
        toggler::Status::Active { is_toggled } => (get_track(is_toggled, false), 1.0),
        toggler::Status::Hovered { is_toggled } => (get_track(is_toggled, true), 1.0),
        toggler::Status::Disabled { is_toggled } => {
            (get_track(is_toggled, false), OFF_TEXT_OPACITY)
        }
    };
    toggler::Style {
        background: Background::Color(track.scale_alpha(opacity)),
        foreground: Background::Color(Color::WHITE.scale_alpha(opacity)),
        text_color: Some(theme.palette().text.scale_alpha(opacity)),
        ..toggler::default(theme, status)
    }
}

//==================================================================================================
// Function Name: get_text_area_style
//   Description: Get the style of a box for several lines with the border of a text box.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of a text box with several lines, for a `text_editor`.
pub fn get_text_area_style(theme: &Theme, status: text_editor::Status) -> text_editor::Style {
    let color = get_control_border_color(
        theme,
        matches!(status, text_editor::Status::Hovered),
        matches!(status, text_editor::Status::Focused { .. }),
    );
    text_editor::Style {
        border: Border {
            color,
            ..get_control_border(theme)
        },
        ..text_editor::default(theme, status)
    }
}

//==================================================================================================
// Function Name: get_field_button_style
//   Description: Get the style of a button which opens a card and looks like a dropdown.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of a button that looks like a dropdown and opens a card.
pub fn get_field_button_style(
    theme: &Theme,
    status: button::Status,
    is_open: bool,
) -> button::Style {
    let is_hovered = status == button::Status::Hovered;
    button::Style {
        background: Some(Background::Color(theme.palette().background)),
        text_color: theme.palette().text,
        border: Border {
            color: get_control_border_color(theme, is_hovered, is_open),
            ..get_control_border(theme)
        },
        ..button::Style::default()
    }
}

//==================================================================================================
// Function Name: get_day_style
//   Description: Get the style of a day tinted when chosen and outlined when it is today.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The style of a day in a calendar, tinted when chosen and outlined when it is today.
pub fn get_day_style(
    is_chosen: bool,
    is_today: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let base = get_nav_button_style(is_chosen)(theme, status);
        button::Style {
            text_color: if is_chosen {
                base.text_color
            } else {
                theme.palette().text
            },
            border: Border {
                color: theme.palette().primary,
                width: if is_today { CONTROL_BORDER_WIDTH } else { 0.0 },
                ..base.border
            },
            ..base
        }
    }
}
