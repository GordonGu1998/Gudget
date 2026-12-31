//==================================================================================================
// Import
//==================================================================================================
// Import the Widgets under Test====================================================================
use gudget::color::{ColorEvent, ColorPicker};
use gudget::dialog::get_dialog_layers;
use gudget::fonts;
use gudget::form::{FORM_TEXT_SIZE, get_text_box};
use gudget::page::{Frame, confirm_text, get_frame};
use gudget::style::get_menu_style;
use gudget::theme::{ThemeOption, get_window_style};

// Import Components from the Iced Library==========================================================
use iced::advanced::graphics::text::font_system;
use iced::advanced::renderer::Style;
use iced::keyboard::{Key, key::Named};
use iced::time::{Duration, Instant};
use iced::widget::{Space, column, container, pin, scrollable, stack, text};
use iced::{Element, Event, Point, Size, Theme, mouse, theme::Mode, window};

// Import the Window without a Screen===============================================================
use iced_test::core::{clipboard, renderer::Headless};
use iced_test::futures::futures::{StreamExt, executor::block_on};
use iced_test::runtime::{Action, UserInterface, task::into_stream, user_interface::Cache};
use iced_test::simulator::{click, tap_key};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of the Window and How Many Points of a Picture Make One of It====================
const WINDOW: Size = Size::new(500.0, 400.0);
const SCALE: f32 = 2.0;

// Define the Places of the First Box and of an Empty Part of the Window============================
const BOX: Point = Point::new(63.0, 16.0);
const EMPTY: Point = Point::new(400.0, 380.0);

// Define the Height of a Box and of the Bar above a Scrolled Page==================================
const BOX_HEIGHT: f32 = 33.4;
const BAR_HEIGHT: f32 = 40.0;

// Define the Colors of the Signs in the Light and the Dark Theme===================================
const WAITING: [[u8; 3]; 2] = [[0xB4, 0x53, 0x09], [0xFB, 0xBF, 0x24]];
const CONFIRMED: [[u8; 3]; 2] = [[0x04, 0x78, 0x57], [0x34, 0xD3, 0x99]];
const REFUSED: [[u8; 3]; 2] = [[0xDC, 0x26, 0x26], [0xF8, 0x71, 0x71]];

//==================================================================================================
// State
//==================================================================================================
// Declare What the Widgets of the Test Window Send=================================================
#[derive(Debug, Clone, PartialEq)]
enum Sent {
    // Tell Which Box Holds Which Text==============================================================
    Typed(usize, String),

    // Tell Which Box Is Confirmed==================================================================
    Confirmed(usize),

    // Tell What the Color Picker Sends=============================================================
    Mixed(ColorEvent),

    // Tell That the Theme Changes==================================================================
    Turned,
}

// Declare What the Test Window Shows===============================================================
#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    // Define Two Boxes with Numbers and One Whose Text Counts at Once==============================
    Boxes,

    // Define the Same Boxes in a Scrolled Page below a Bar=========================================
    Scrolled,

    // Define the Same Boxes without the Layers of Dialogs==========================================
    Plain,

    // Define a Box Too Narrow for a Sign===========================================================
    Narrow,

    // Define the Color Picker======================================================================
    Color,
}

// Declare a Program Which Takes Numbers from Zero to a Hundred=====================================
struct Program {
    // Define the Page with the Boxes===============================================================
    page: Page,

    // Define the Texts in the Boxes================================================================
    texts: [String; 3],

    // Define the Values the Program Keeps==========================================================
    kept: [String; 3],

    // Define the Color Picker under Test===========================================================
    color: ColorPicker,

    // Define the Window with Its Time and the Place of the Mouse===================================
    renderer: iced::Renderer,

    // Define the State Kept between Frames=========================================================
    cache: Option<Cache>,

    // Define the Time of the Test==================================================================
    now: Instant,

    // Define the Place of the Mouse================================================================
    mouse: Point,

    // Define Whether the Theme Is Dark=============================================================
    is_dark: bool,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Program {
    //==============================================================================================
    // Function Name: new
    //   Description: Open a page with the first box clicked and its cursor at the end.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn new(page: Page) -> Self {
        Self::new_with_backend(page, None)
    }

    //==============================================================================================
    // Function Name: new_with_backend
    //   Description: Open a page with a chosen renderer backend and the first box clicked.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn new_with_backend(page: Page, backend: Option<&str>) -> Self {
        for bytes in fonts::BYTES {
            let mut system = font_system().write().expect("the fonts");
            system.load_font(bytes.into());
        }
        let renderer = <iced::Renderer as Headless>::new(fonts::REGULAR, 16.into(), backend);
        let texts = ["9.000", "7.000", "Gear"].map(String::from);
        let mut program = Self {
            page,
            kept: texts.clone(),
            texts,
            color: ColorPicker::new([1, 2, 3]),
            renderer: block_on(renderer).expect("the renderer"),
            cache: Some(Cache::new()),
            now: Instant::now(),
            mouse: BOX,
            is_dark: false,
        };
        if page == Page::Scrolled {
            program.mouse.y += BAR_HEIGHT;
        }
        program.press(click());

        // Go from the Button of the Color Picker into Its Card=====================================
        if page == Page::Color {
            program.press(tap_key(Named::Tab, None));
        }
        program.press(tap_key(Named::End, None));
        program
    }

    //==============================================================================================
    // Function Name: get_view
    //   Description: Build the view of the page.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_view(&self) -> Element<'static, Sent> {
        let get_box = |number: usize| {
            get_text_box("Float", &self.texts[number])
                .on_input(move |text| Sent::Typed(number, text))
                .on_submit(Sent::Confirmed(number))
        };
        let name = get_text_box("Name", &self.texts[2]).on_input(|text| Sent::Typed(2, text));
        let boxes = column![get_box(0), get_box(1), name];
        let page: Element<'_, Sent> = match self.page {
            Page::Boxes | Page::Plain => boxes.into(),
            Page::Scrolled => {
                let far = Space::new().height(1000.0);
                scrollable(column![boxes, far]).into()
            }
            Page::Narrow => get_box(0).width(70.0).into(),
            Page::Color => self.color.get_view(Sent::Mixed),
        };
        let window = get_frame(Frame {
            menu_bar: None,
            top_bar: (self.page == Page::Scrolled).then(|| Space::new().height(BAR_HEIGHT).into()),
            side_bar: None,
            page,
            nav_bar: None,
        });
        if self.page == Page::Plain {
            window
        } else {
            get_dialog_layers(window, Vec::new())
        }
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Take a message as a program does.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn update(&mut self, message: Sent) {
        match message {
            Sent::Typed(number, text) => self.texts[number] = text,
            Sent::Confirmed(number) => {
                let value = self.texts[number].trim().parse::<f64>();
                if let Some(value) = value.ok().filter(|value| *value > 0.0) {
                    self.kept[number] = format!("{:.3}", value.min(100.0));
                }
                self.texts[number].clone_from(&self.kept[number]);
            }
            Sent::Mixed(event) => self.color.update(event),
            Sent::Turned => self.texts = ["3.000", "4.000", "Wave"].map(String::from),
        }
    }

    //==============================================================================================
    // Function Name: press
    //   Description: Send events to the window at once and its messages to the program.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn press(&mut self, events: impl IntoIterator<Item = Event>) {
        let events = events.into_iter().collect::<Vec<_>>();
        let cache = self.cache.take().expect("the window");
        let mut window = UserInterface::build(self.get_view(), WINDOW, cache, &mut self.renderer);
        let mut sent = Vec::new();
        let cursor = mouse::Cursor::Available(self.mouse);
        let clipboard = &mut clipboard::Null;
        let _ = window.update(&events, cursor, &mut self.renderer, clipboard, &mut sent);
        self.cache = Some(window.into_cache());
        sent.into_iter().for_each(|message| self.update(message));
    }

    //==============================================================================================
    // Function Name: write
    //   Description: Write a text over the one of the box with the cursor.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn write(&mut self, typed: &str) {
        for _ in 0..12 {
            self.press(tap_key(Named::Backspace, None));
        }
        for letter in typed.chars().map(|letter| letter.to_string()) {
            let key = Key::Character(letter.as_str().into());
            self.press(tap_key(key, Some(letter.as_str().into())));
        }
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the window with something above it after some milliseconds.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn draw(&mut self, wait: u64, above: Option<Element<'static, Sent>>) -> Vec<u8> {
        self.now += Duration::from_millis(wait);
        let option = if self.is_dark {
            ThemeOption::Dark
        } else {
            ThemeOption::Light
        };
        let theme: Theme = option.resolve(Mode::None);
        let look = get_window_style(&theme);
        let style = Style {
            text_color: look.text_color,
        };
        let cursor = mouse::Cursor::Unavailable;
        let events = [Event::Window(window::Event::RedrawRequested(self.now))];

        // Keep the State Only of the Window without Anything above It==============================
        let (view, cache) = match above {
            Some(above) => (stack![self.get_view(), above].into(), Cache::new()),
            None => (self.get_view(), self.cache.take().expect("the window")),
        };
        let mut window = UserInterface::build(view, WINDOW, cache, &mut self.renderer);
        let clipboard = &mut clipboard::Null;
        let _ = window.update(
            &events,
            cursor,
            &mut self.renderer,
            clipboard,
            &mut Vec::new(),
        );
        window.draw(&mut self.renderer, &theme, &style, cursor);
        let cache = window.into_cache();
        let [width, height] = get_size();
        let size = Size::new(width as u32, height as u32);
        let picture = self.renderer.screenshot(size, SCALE, look.background_color);

        // Keep the Texts of the Window Alive until Its Picture Is Taken============================
        self.cache.get_or_insert(cache);
        picture
    }

    //==============================================================================================
    // Function Name: get_border
    //   Description: Get the color of the left border of a box after some milliseconds.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_border(&mut self, number: usize, wait: u64) -> [u8; 3] {
        let height = BOX_HEIGHT * number as f32;
        get_color(&self.draw(wait, None), Point::new(0.0, BOX.y + height))
    }
}

//==================================================================================================
// Helper Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_size
//   Description: Get the width and the height of a picture.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_size() -> [usize; 2] {
    [WINDOW.width, WINDOW.height].map(|length| (length * SCALE) as usize)
}

//==================================================================================================
// Function Name: get_color
//   Description: Get the color at a place of the window.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_color(picture: &[u8], place: Point) -> [u8; 3] {
    let [x, y] = [place.x, place.y].map(|length| (length * SCALE) as usize);
    let start = 4 * (y * get_size()[0] + x);
    [0, 1, 2].map(|part| picture[start + part])
}

//==================================================================================================
// Function Name: has_color
//   Description: Check whether a part of a picture has a point with a color.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn has_color(picture: &[u8], start: Point, end: Point, color: [u8; 3]) -> bool {
    let part = get_part(picture, start, end);
    part.as_chunks::<4>()
        .0
        .iter()
        .any(|point| point[..3] == color)
}

//==================================================================================================
// Function Name: get_part
//   Description: Cut a part out of a picture from one corner to the other.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_part(picture: &[u8], start: Point, end: Point) -> Vec<u8> {
    let [left, top, right, bottom] =
        [start.x, start.y, end.x, end.y].map(|length| (length * SCALE) as usize);
    let row = get_size()[0];
    (top..bottom)
        .flat_map(|y| picture[4 * (y * row + left)..4 * (y * row + right)].to_vec())
        .collect()
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn a_box_tells_what_became_of_its_text() {
    for is_dark in [false, true] {
        let mut program = Program::new(Page::Boxes);
        program.is_dark = is_dark;
        let theme = usize::from(is_dark);
        let focused = program.get_border(0, 0);

        // Wait Only While the Text Is Changed======================================================
        program.write("9.0001");
        assert_eq!(program.get_border(0, 0), WAITING[theme]);
        program.write("9.000");
        assert_eq!(program.get_border(0, 0), focused);

        // Confirm for a Second and Fade============================================================
        program.write("8");
        program.press(tap_key(Named::Enter, None));
        assert_eq!(program.get_border(0, 0), CONFIRMED[theme]);
        assert_eq!(program.get_border(0, 990), CONFIRMED[theme]);
        let faded = program.get_border(0, 135);
        assert!(faded != CONFIRMED[theme] && faded != focused, "{faded:?}");
        assert_eq!(program.get_border(0, 200), focused);

        // Refuse Until the Next Key================================================================
        program.write("-5");
        program.press(tap_key(Named::Enter, None));
        assert_eq!(program.get_border(0, 4900), REFUSED[theme]);
        program.press(tap_key(Named::End, None));
        assert_eq!(program.get_border(0, 0), focused);
    }
}

#[test]
fn every_way_to_confirm_shows_its_sign() {
    let ask: fn(&mut Program) = |program| {
        let mut stream = into_stream(confirm_text::<Sent>()).expect("the task");
        while let Some(action) = block_on(stream.next()) {
            match action {
                Action::Widget(mut operation) => {
                    let cache = program.cache.take().expect("the window");
                    let view = program.get_view();
                    let renderer = &mut program.renderer;
                    let mut window = UserInterface::build(view, WINDOW, cache, renderer);
                    window.operate(renderer, operation.as_mut());
                    program.cache = Some(window.into_cache());
                    let _ = operation.finish();
                }
                Action::Output(message) => program.update(message),
                _ => {}
            }
        }
    };
    let leave: fn(&mut Program) = |program| {
        program.mouse = EMPTY;
        program.press(click().take(1));
    };
    let tab: fn(&mut Program) = |program| program.press(tap_key(Named::Tab, None));
    for confirm in [ask, leave, tab] {
        for (typed, color) in [("8", CONFIRMED[0]), ("x", REFUSED[0])] {
            let mut program = Program::new(Page::Boxes);
            program.write(typed);
            confirm(&mut program);
            assert_eq!(program.get_border(0, 0), color, "{typed}");
        }
    }

    // Show the Answer of One Box beside the Waiting Text of the Next One===========================
    let mut program = Program::new(Page::Boxes);
    program.write("8");
    tab(&mut program);
    let _ = program.draw(0, None);
    program.write("6");
    let borders = [0, 1].map(|number| program.get_border(number, 100));
    assert_eq!(borders, [CONFIRMED[0], WAITING[0]]);

    // Leave a Box Alone Whose Text Counts at Once==================================================
    tab(&mut program);
    let _ = program.draw(3000, None);
    let focused = program.get_border(2, 0);
    program.write("Wave");
    assert_eq!(program.get_border(2, 0), focused);
}

#[test]
fn a_wrong_text_gets_a_reason() {
    for (typed, note) in [
        ("9", None),
        ("1e1", None),
        ("", Some("The box was empty. Kept 9.000.")),
        ("1,5", Some("“1,5” is not a number. Kept 9.000.")),
        ("nan", Some("“nan” is not a number. Kept 9.000.")),
        ("-5", Some("“-5” is not allowed here. Kept 9.000.")),
        ("500", Some("“500” is not allowed here. Set to 100.000.")),
        (
            "12345678901234567x",
            Some("“123456789012345…” is not a number. Kept 9.000."),
        ),
    ] {
        let mut program = Program::new(Page::Boxes);
        program.write(typed);
        program.press(tap_key(Named::Enter, None));
        let shown = program.draw(0, None);

        // Compare the Note with the Same Text in the Surface of a Menu=============================
        let above = note.map(|note| {
            let card = container(text(note).size(FORM_TEXT_SIZE * 0.8))
                .height(32.0)
                .padding([0.0, 12.0])
                .align_y(iced::Alignment::Center)
                .style(get_menu_style);
            pin(card).x(0.0).y(37.4).into()
        });
        let mut other = Program::new(Page::Boxes);
        let expected = other.draw(0, above);
        let [start, end] = [Point::new(1.0, 39.0), Point::new(499.0, 68.0)];
        let [shown, expected] = [shown, expected].map(|picture| get_part(&picture, start, end));
        let num_other = shown
            .iter()
            .zip(&expected)
            .filter(|(a, b)| a.abs_diff(**b) > 24);
        assert!(num_other.count() < shown.len() / 500, "{typed}");
    }
}

#[test]
fn a_sign_stays_on_its_box() {
    let end = Point::new(WINDOW.width, WINDOW.height);

    // Draw the Icon Only Where the Text Leaves It a Place==========================================
    for (page, width, has_icon) in [(Page::Boxes, 126.0, true), (Page::Narrow, 70.0, false)] {
        let mut program = Program::new(page);
        program.write("8.125");
        let picture = program.draw(0, None);
        let [start, end] = [Point::new(3.0, 3.0), Point::new(width - 3.0, 30.0)];
        assert_eq!(has_color(&picture, start, end, WAITING[0]), has_icon);
        assert_eq!(get_color(&picture, Point::new(0.0, BOX.y)), WAITING[0]);
    }

    // Follow the Box While the Page Scrolls in Both Renderers======================================
    for backend in [None, Some("tiny-skia")] {
        let mut program = Program::new_with_backend(Page::Scrolled, backend);
        program.write("8");
        for (lines, is_shown) in [(0.0, true), (20.0, true), (100.0, false)] {
            let delta = mouse::ScrollDelta::Pixels { x: 0.0, y: -lines };
            program.press([Event::Mouse(mouse::Event::WheelScrolled { delta })]);
            let picture = program.draw(0, None);
            let bar = Point::new(WINDOW.width, BAR_HEIGHT);
            assert!(
                !has_color(&picture, Point::ORIGIN, bar, WAITING[0]),
                "{backend:?} {lines}"
            );
            let page = Point::new(0.0, BAR_HEIGHT);
            assert_eq!(
                has_color(&picture, page, end, WAITING[0]),
                is_shown,
                "{backend:?} {lines}"
            );

            // Move the Top of the Border behind the Bar============================================
            let top = Point::new(30.0, BAR_HEIGHT);
            assert_eq!(
                get_color(&picture, top) == WAITING[0],
                lines < 1.0,
                "{backend:?} {lines}"
            );
        }
    }

    // Reach the Box in the Card of the Color Picker================================================
    for (typed, color) in [
        ("#12", WAITING[0]),
        ("#12\n", REFUSED[0]),
        ("#112233\n", CONFIRMED[0]),
    ] {
        let mut program = Program::new(Page::Color);
        program.write(typed.trim());
        if typed.ends_with('\n') {
            program.press(tap_key(Named::Enter, None));
        }
        let picture = program.draw(0, None);
        assert!(has_color(&picture, Point::ORIGIN, end, color), "{typed}");
    }

    // Draw Once in Layers inside Each Other========================================================
    let pictures = [Page::Boxes, Page::Plain].map(|page| {
        let mut program = Program::new(page);
        program.write("8");
        program.press(tap_key(Named::Enter, None));
        let _ = program.draw(0, None);
        program.draw(1125, None)
    });
    assert!(pictures[0] == pictures[1]);
}

#[test]
fn a_new_page_gets_no_sign_of_the_old_one() {
    for is_drawn in [false, true] {
        let mut program = Program::new(Page::Boxes);
        let normal = program.get_border(1, 0);
        program.write("8");
        program.mouse = EMPTY;
        let mut events = click();
        program.press(events.next());
        if is_drawn {
            assert_eq!(program.get_border(0, 0), CONFIRMED[0]);
        }
        program.press(events);
        program.update(Sent::Turned);
        assert_eq!(program.get_border(0, 0), normal, "{is_drawn}");
    }
}
