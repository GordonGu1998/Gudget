//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Overlay, Shell, Widget, overlay};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{button, column, container, row, rule, text};
use iced::{Alignment, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector};
use iced::{mouse, touch, window};

// Import the Shared Sizes==========================================================================
use crate::sizes::MENU_BAR_HEIGHT;

// Import the Style of the Bar and of the Open Menu=================================================
use crate::style::{
    BAR_INSET, get_bar_style, get_menu_item_style, get_menu_keys_style, get_menu_style,
    get_nav_button_style,
};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Text Size of the Titles and the Items=================================================
const MENU_TEXT_SIZE: f32 = 15.0;

// Define the Inset of a Title from the Edges of the Bar============================================
const TITLE_INSET: f32 = 2.0;

// Define the Padding beside the Text of a Title====================================================
const TITLE_PADDING: f32 = 12.0;

// Define the Width of the Items in an Open Menu====================================================
const ITEM_WIDTH: f32 = 17.0 * MENU_TEXT_SIZE;

// Define the Padding of an Item and the Gap between Its Label and Its Shortcut=====================
const ITEM_PADDING: [f32; 2] = [5.0, 10.0];
const ITEM_GAP: f32 = 12.0;

// Define the Padding of a Divider and Its Thickness================================================
const DIVIDER_PADDING: [f32; 2] = [4.0, 8.0];
const DIVIDER_THICKNESS: f32 = 1.0;

// Define the Padding between the Border of an Open Menu and Its Items==============================
const MENU_PADDING: f32 = 4.0;

// Define the Gap between a Title and Its Open Menu=================================================
const MENU_GAP: f32 = 4.0;

//==================================================================================================
// State
//==================================================================================================
// Declare One Menu of the Bar======================================================================
pub struct Menu<'a, Message> {
    // Define the Title Shown in the Bar============================================================
    pub title: &'a str,

    // Define the Items from Top to Bottom==========================================================
    pub items: Vec<MenuItem<'a, Message>>,
}

// Declare One Item of a Menu=======================================================================
pub struct MenuItem<'a, Message> {
    // Define the Label with the Text of the Shortcut the Program Handles===========================
    pub label: &'a str,
    pub keys: String,

    // Define the Message of the Item Dimmed without One============================================
    pub on_press: Option<Message>,

    // Define Whether a Divider Stands above the Item===============================================
    pub has_divider: bool,
}

// Declare the Title in the Bar with the Menu It Opens==============================================
struct MenuTitle<'a, Message> {
    // Define the Text of the Title and the List of Items===========================================
    children: [Element<'a, Message>; 2],
}

// Declare What the Title Remembers between Two Views===============================================
#[derive(Default)]
struct TitleState {
    is_open: bool,
    is_hovered: bool,
}

// Declare the Open Menu Floating above the Page====================================================
struct OpenMenu<'a, 'b, Message> {
    // Define the List of Items with Its State======================================================
    list: &'b mut Element<'a, Message>,
    tree: &'b mut Tree,

    // Define Whether the Menu Is Still Open========================================================
    is_open: &'b mut bool,

    // Define the Place of the Title in the Window==================================================
    title: Rectangle,
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<Message> Widget<Message, Theme, Renderer> for MenuTitle<'_, Message> {
    //==============================================================================================
    // Function Name: tag
    //   Description: Mark the state as the one of a title.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<TitleState>()
    }

    //==============================================================================================
    // Function Name: state
    //   Description: Start with a closed menu.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn state(&self) -> tree::State {
        tree::State::new(TitleState::default())
    }

    //==============================================================================================
    // Function Name: children
    //   Description: Define the state trees of the title and the items.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    //==============================================================================================
    // Function Name: diff
    //   Description: Update the state trees of the title and the items.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    //==============================================================================================
    // Function Name: size
    //   Description: Take the width of the text and the height of the bar.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fill)
    }

    //==============================================================================================
    // Function Name: layout
    //   Description: Lay out the title alone since the items float above the page.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let [title, _] = &mut self.children;
        let node = title
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    //==============================================================================================
    // Function Name: operate
    //   Description: Pass an operation to the title.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        for (title, part) in self.children.iter_mut().zip(layout.children()) {
            title
                .as_widget_mut()
                .operate(&mut tree.children[0], part, renderer, operation);
        }
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Open or close the menu on a press and redraw when the cursor comes or goes.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<TitleState>();
        let is_hovered = cursor.is_over(layout.bounds());
        if is_hovered != state.is_hovered {
            state.is_hovered = is_hovered;
            shell.request_redraw();
        }
        if is_hovered && is_press(event) {
            state.is_open = !state.is_open;
            shell.capture_event();
            shell.request_redraw();
        }
    }

    //==============================================================================================
    // Function Name: mouse_interaction
    //   Description: Show the pointer of a button over the title.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the title tinted like a selected tab while its menu is open.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<TitleState>();
        let status = if cursor.is_over(layout.bounds()) {
            button::Status::Hovered
        } else {
            button::Status::Active
        };
        let look = get_nav_button_style(state.is_open)(theme, status);
        if let Some(background) = look.background {
            let quad = Quad {
                bounds: layout.bounds(),
                border: look.border,
                shadow: look.shadow,
                snap: look.snap,
            };
            renderer.fill_quad(quad, background);
        }
        let style = renderer::Style {
            text_color: look.text_color,
        };
        for (title, part) in self.children.iter().zip(layout.children()) {
            title.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                &style,
                part,
                cursor,
                viewport,
            );
        }
    }

    //==============================================================================================
    // Function Name: overlay
    //   Description: Float the items above the page while the menu is open.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _renderer: &Renderer,
        _viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<TitleState>();
        if !state.is_open {
            return None;
        }
        let [_, list] = &mut self.children;
        Some(overlay::Element::new(Box::new(OpenMenu {
            list,
            tree: &mut tree.children[1],
            is_open: &mut state.is_open,
            title: layout.bounds() + translation,
        })))
    }
}

//==================================================================================================
// Overlay Logic
//==================================================================================================
impl<Message> Overlay<Message, Theme, Renderer> for OpenMenu<'_, '_, Message> {
    //==============================================================================================
    // Function Name: layout
    //   Description: Place the items below the title and inside the window.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let limits = layout::Limits::new(Size::ZERO, bounds);
        let node = self
            .list
            .as_widget_mut()
            .layout(self.tree, renderer, &limits);
        let left = self.title.x.min(bounds.width - node.size().width).max(0.0);
        node.move_to(Point::new(
            left,
            self.title.y + self.title.height + MENU_GAP,
        ))
    }

    //==============================================================================================
    // Function Name: operate
    //   Description: Pass an operation to the items.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.list
            .as_widget_mut()
            .operate(self.tree, layout, renderer, operation);
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Pass an event to the items and close the menu when it is done.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        // Ignore the Events Left After the Menu Closed=============================================
        if !*self.is_open {
            return;
        }

        // Pass the Event to the Items and Note a Choice============================================
        let mut messages = Vec::new();
        let mut items = Shell::new(&mut messages);
        self.list.as_widget_mut().update(
            self.tree,
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            &mut items,
            &layout.bounds(),
        );
        let is_chosen = !items.is_empty();
        shell.merge(items, |message| message);

        // Close on Escape or a Shortcut and on a Press Elsewhere or Another Window=================
        let is_left = match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => match key {
                Key::Named(Named::Escape) => {
                    shell.capture_event();
                    true
                }
                Key::Character(_) => true,
                _ => false,
            },
            Event::Window(window::Event::Unfocused) => true,
            _ => is_press(event) && !cursor.is_over(layout.bounds()) && !cursor.is_over(self.title),
        };
        if is_chosen || is_left {
            *self.is_open = false;
            shell.request_redraw();
        }
    }

    //==============================================================================================
    // Function Name: mouse_interaction
    //   Description: Take the pointer of the items and hide the cursor from the page below.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if !*self.is_open || !cursor.is_over(layout.bounds()) {
            return mouse::Interaction::None;
        }
        self.list
            .as_widget()
            .mouse_interaction(self.tree, layout, cursor, &layout.bounds(), renderer)
            .max(mouse::Interaction::Idle)
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the items on their card.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.list.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &layout.bounds(),
        );
    }
}

//==================================================================================================
// Function Name: is_press
//   Description: Check whether an event is a press of the left mouse button or of a finger.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn is_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

//==================================================================================================
// Function Name: get_menu_list
//   Description: Generate the items of an open menu with their shortcuts and dividers.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_menu_list<'a, Message: Clone + 'a>(
    items: Vec<MenuItem<'a, Message>>,
) -> Element<'a, Message> {
    let list = items.into_iter().fold(column![], |list, item| {
        // Define the Divider above the Item========================================================
        let divider = item
            .has_divider
            .then(|| container(rule::horizontal(DIVIDER_THICKNESS)).padding(DIVIDER_PADDING));

        // Define the Label on the Left and the Shortcut on the Right===============================
        let is_enabled = item.on_press.is_some();
        let content = row![
            text(item.label).size(MENU_TEXT_SIZE).width(Length::Fill),
            text(item.keys)
                .size(MENU_TEXT_SIZE)
                .style(get_menu_keys_style(is_enabled)),
        ]
        .spacing(ITEM_GAP)
        .align_y(Alignment::Center);

        // Define the Button Which Sends the Message================================================
        let button = button(content)
            .on_press_maybe(item.on_press)
            .width(Length::Fill)
            .padding(ITEM_PADDING)
            .style(get_menu_item_style);
        list.push(divider).push(button)
    });
    container(list.width(ITEM_WIDTH))
        .padding(MENU_PADDING)
        .style(get_menu_style)
        .into()
}

//==================================================================================================
// Function Name: get_menu_bar
//   Description: Generate the menu bar in the window for a system without a native one.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_menu_bar<'a, Message: Clone + 'a>(
    menus: Vec<Menu<'a, Message>>,
) -> Element<'a, Message> {
    let titles = menus.into_iter().fold(row![], |titles, menu| {
        let title = container(text(menu.title).size(MENU_TEXT_SIZE))
            .center_y(Length::Fill)
            .padding([0.0, TITLE_PADDING]);
        titles.push(Element::new(MenuTitle {
            children: [title.into(), get_menu_list(menu.items)],
        }))
    });
    container(titles)
        .width(Length::Fill)
        .height(MENU_BAR_HEIGHT)
        .padding([TITLE_INSET, BAR_INSET])
        .style(get_bar_style)
        .into()
}
