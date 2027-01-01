//==================================================================================================
// Import
//==================================================================================================
// Import the Example and the Widgets under Test====================================================
use gudget::bar::get_side_bar;
use gudget::button::get_primary_button;
use gudget::dialog::{
    Answer, Answers, DIALOG_MIN_WIDTH, Progress, Stage, StageState, Status, get_dialog_layers,
    get_message_dialog, get_progress_dialog, get_progress_width,
};
use gudget::entry::{
    get_rounded_text, get_unit_text, validate_float_range, validate_fraction,
    validate_integer_input, validate_non_negative_float, validate_positive_float,
    validate_si_float,
};
use gudget::form::FORM_GAP;
use gudget::help::{get_info_icon, get_tip};
use gudget::menu::{Menu, MenuItem, get_menu_bar};
use gudget::page::{Frame, get_frame, get_page_row};
use gudget::pill::{get_note_stack, get_segmented_pill};
use gudget::sizes::{FORM_MIN_WIDTH, PAGE_MIN_GAP};
use gudget::style::{get_menu_style, get_nav_button_style, get_primary_button_style};
use gudget::theme::{Accent, ThemeOption, get_accent_text, get_window_color};
use gudget::{Icon, fonts, style};
use gudget_gallery::Gallery;
use gudget_gallery::program::{Domain, Message, Page, Part, Program};

// Import Components from the Iced Library==========================================================
use iced::advanced::widget::{Id, Operation, operation::Scrollable};
use iced::keyboard::key::Named;
use iced::widget::{button, column, container, text};
use iced::{
    Background, Color, Element, Event, Length, Point, Rectangle, Settings, Size, Theme, Vector,
    color, keyboard, mouse, theme::Mode, window,
};

// Import the Window without a Screen===============================================================
use iced_test::Simulator;
use iced_test::core::{clipboard, event, renderer, renderer::Headless};
use iced_test::runtime::{UserInterface, user_interface::Cache};
use iced_test::simulator::{click as get_click, tap_key};

// Import the Time an Operation Has Taken===========================================================
use std::time::Duration;

//==================================================================================================
// Helper Functions
//==================================================================================================
//==================================================================================================
// Function Name: open
//   Description: Open a view of a given size in a window without a screen.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
fn open<'a>(size: Size, view: Element<'a, Message>) -> Simulator<'a, Message> {
    let settings = Settings {
        default_font: fonts::REGULAR,
        fonts: fonts::BYTES.map(Into::into).to_vec(),
        ..Settings::default()
    };
    Simulator::with_size(settings, size, view)
}

//==================================================================================================
// Function Name: click
//   Description: Click a text of the example and hand the messages back to it.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn click(program: &mut Program, label: &str) {
    let mut window = open(Size::new(1512.0, 821.0), program.view());
    window.click(label).expect(label);
    let messages: Vec<Message> = window.into_messages().collect();
    assert_eq!(messages.len(), 1, "{label} sends one message");
    for message in messages {
        program.update(message);
    }
}

//==================================================================================================
// Function Name: press
//   Description: Press a key in a view and count the messages it sends.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn press(view: Element<'_, Message>, events: Vec<Event>) -> Vec<Message> {
    let mut window = open(Size::new(700.0, 500.0), view);
    let _ = window.simulate(events);
    window.into_messages().collect()
}

// Declare a Reader of the Scroll Position of a Page================================================
struct ScrollReader(f32);

impl Operation for ScrollReader {
    //==============================================================================================
    // Function Name: traverse
    //   Description: Visit every part of the page.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    //==============================================================================================
    // Function Name: scrollable
    //   Description: Keep the largest distance scrolled.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.0 = self.0.max(translation.y);
    }
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn every_bar_opens_its_page() {
    let mut program = Program::default();
    click(&mut program, "Loads");
    assert_eq!(program.page, Page::Loads);
    click(&mut program, "Run");
    assert_eq!(program.domain, Domain::Run);
    click(&mut program, "Settings");
    assert_eq!(program.part, Part::Settings);
    click(&mut program, "Dark");
    assert_eq!(program.theme, ThemeOption::Dark);
}

#[test]
fn table_adds_and_switches_answer() {
    let mut program = Program {
        page: Page::Loads,
        ..Program::default()
    };
    click(&mut program, "Add");
    assert_eq!(program.loads.len(), 3);
    click(&mut program, "2");
    assert_eq!(program.selected, Some(1));
    click(&mut program, "Axes");
    assert!(!program.has_axes);
}

#[test]
fn dialog_covers_the_window() {
    let mut program = Program {
        domain: Domain::Run,
        ..Program::default()
    };
    click(&mut program, "Run…");
    assert!(program.is_asking);

    // Click a Bar behind the Veil==================================================================
    let mut window = open(Size::new(1512.0, 821.0), program.view());
    window.click("Settings").expect("the bar");
    assert_eq!(window.into_messages().count(), 0);

    // Go on to the Operation Pause It and Cancel It================================================
    click(&mut program, "Continue");
    assert!(!program.is_asking);
    click(&mut program, "Pause");
    assert_eq!(program.work, Some(true));
    click(&mut program, "Resume");
    assert_eq!(program.work, Some(false));
    click(&mut program, "Cancel");
    assert_eq!(program.work, None);

    // Reach the Bar Again==========================================================================
    click(&mut program, "Settings");
    assert_eq!(program.part, Part::Settings);
}

#[test]
fn dialog_answers_to_its_keys() {
    let answer = |label, message| Answer {
        label,
        on_press: Some(message),
    };
    let (accept, cancel) = (Message::WorkStarted, Message::WorkCancelled);
    let ask = |has_cancel: bool, has_other: bool| {
        let answers = Answers {
            accept: answer("OK", accept.clone()),
            cancel: has_cancel.then(|| answer("Cancel", cancel.clone())),
            other: has_other.then(|| answer("Later", Message::Pressed)),
        };
        get_message_dialog("Title", String::from("Detail"), answers)
    };
    let tap = |key: Named| tap_key(key, None).collect::<Vec<Event>>();

    // Accept with Enter and Cancel with Escape Which Closes a Dialog with a Single Button==========
    let sent = press(ask(true, true), tap(Named::Enter));
    assert!(matches!(sent[..], [Message::WorkStarted]));
    let sent = press(ask(true, true), tap(Named::Escape));
    assert!(matches!(sent[..], [Message::WorkCancelled]));
    let sent = press(ask(false, false), tap(Named::Escape));
    assert!(matches!(sent[..], [Message::WorkStarted]));
    assert!(press(ask(false, true), tap(Named::Escape)).is_empty());

    // Ignore a Key Held Down Already or Pressed with a Modifier====================================
    for is_held in [true, false] {
        let mut events = tap(Named::Enter);
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            repeat, modifiers, ..
        }) = &mut events[0]
        {
            *repeat = is_held;
            if !is_held {
                *modifiers = keyboard::Modifiers::COMMAND;
            }
        }
        assert!(press(ask(true, false), events).is_empty(), "{is_held}");
    }

    // Give the Keys to the Dialog on Top Alone=====================================================
    let window = || text("Window").into();
    let layers = get_dialog_layers(window(), vec![ask(false, false), ask(true, false)]);
    let sent = press(layers, tap(Named::Escape));
    assert!(matches!(sent[..], [Message::WorkCancelled]));
    let layers = get_dialog_layers(window(), vec![ask(false, false), ask(false, true)]);
    assert!(press(layers, tap(Named::Escape)).is_empty());

    // Leave an Operation to the Mouse==============================================================
    for key in [Named::Enter, Named::Escape] {
        let program = Program {
            work: Some(false),
            ..Program::default()
        };
        assert!(press(program.view(), tap(key)).is_empty());
    }
}

#[test]
fn a_long_message_keeps_its_buttons_in_sight() {
    for (height, num_line) in [
        (300.0, 1),
        (300.0, 60),
        (640.0, 24),
        (640.0, 60),
        (900.0, 40),
    ] {
        let answers = Answers {
            accept: Answer {
                label: "OK",
                on_press: Some(Message::Pressed),
            },
            cancel: None,
            other: None,
        };
        let detail = vec!["One line"; num_line].join("\n");
        let dialog = get_message_dialog("Title", detail, answers);
        let page = container("").width(Length::Fill).height(Length::Fill);
        let layers = get_dialog_layers(page.into(), vec![dialog]);
        let mut window = open(Size::new(960.0, height), layers);
        let label = window.find("OK").expect("the button").bounds();
        let title = window.find("Title").expect("the title").bounds();
        assert!(
            title.y > 20.0 && label.height > 15.0 && label.y + label.height < height - 40.0,
            "{num_line} lines in {height} leave the button at {label:?}"
        );
        window.click("OK").expect("the button");
        assert_eq!(window.into_messages().count(), 1);
    }
}

#[test]
fn dialog_keeps_the_page_behind() {
    let size = Size::new(1512.0, 500.0);
    let mut program = Program::default();
    let _ = open(size, program.view());
    let mut renderer = iced_test::futures::futures::executor::block_on(
        <iced::Renderer as Headless>::new(fonts::REGULAR, 16.into(), None),
    )
    .expect("the renderer");
    let mut cache = Cache::new();
    let mut run = |program: &Program, cursor: Point, events: Vec<Event>| {
        let view = program.view();
        let mut window =
            UserInterface::build(view, size, std::mem::take(&mut cache), &mut renderer);
        let mut messages = Vec::new();
        let cursor = mouse::Cursor::Available(cursor);
        let clipboard = &mut clipboard::Null;
        let (_, statuses) = window.update(&events, cursor, &mut renderer, clipboard, &mut messages);
        let mut reader = ScrollReader(0.0);
        window.operate(&renderer, &mut reader);
        cache = window.into_cache();
        (messages, statuses, reader.0)
    };
    let get_letter = || tap_key(keyboard::Key::Character("7".into()), Some("7".into()));

    // Scroll the Form and Find the Box of the Radius Where It Is Now===============================
    let form = Point::new(400.0, 300.0);
    let delta = mouse::ScrollDelta::Pixels { x: 0.0, y: -20.0 };
    let wheel = Event::Mouse(mouse::Event::WheelScrolled { delta });
    let scrolled = run(&program, form, vec![wheel]).2;
    assert!(scrolled > 0.0, "the form scrolls");
    let label = open(size, program.view())
        .find("Outer Radius:")
        .expect("the row")
        .bounds();
    let radius = Point::new(label.x + label.width + 60.0, label.center_y() - scrolled);

    // Type into the Box============================================================================
    let _ = run(&program, radius, get_click().collect());
    let (messages, _, _) = run(&program, radius, get_letter().collect());
    assert!(matches!(messages[..], [Message::RadiusChanged(_)]));

    // Keep the Letters from the Box and Leave Them to the Shortcuts of the Program=================
    program.is_asking = true;
    let (messages, statuses, position) = run(&program, radius, get_letter().collect());
    assert!(messages.is_empty(), "{messages:?}");
    assert_eq!(statuses[0], event::Status::Ignored);
    assert_eq!(position, scrolled);

    // Go on Typing at the Same Place after the Dialog==============================================
    program.is_asking = false;
    let (messages, _, position) = run(&program, radius, get_letter().collect());
    assert!(matches!(messages[..], [Message::RadiusChanged(_)]));
    assert_eq!(position, scrolled);
}

#[test]
fn dialog_buttons_hold_long_labels() {
    let get_places = |labels: [&'static str; 3]| {
        let [accept, cancel, other] = labels.map(|label| Answer {
            label,
            on_press: Some(Message::Pressed),
        });
        let answers = Answers {
            accept,
            cancel: Some(cancel),
            other: Some(other),
        };
        let dialog = get_message_dialog("Title", String::from("Detail"), answers);
        let mut window = open(Size::new(1200.0, 500.0), dialog);
        labels.map(|label| window.find(label).expect(label).bounds())
    };

    // Expect One Line on Every Button Side by Side=================================================
    let short = get_places(["Save", "Cancel", "Leave"]);
    let long = get_places([
        "Save and Close the Window",
        "Go Back to the Page",
        "Leave without Saving Anything",
    ]);
    assert!(long.iter().all(|place| place.height == short[0].height));
    assert!(long[2].x + long[2].width < long[1].x && long[1].x + long[1].width < long[0].x);

    // Expect the Usual Width for Short Labels======================================================
    let step = short[0].center_x() - short[1].center_x();
    assert!((step - 124.0).abs() < 1.0, "{step}");
}

#[test]
fn progress_keeps_its_size() {
    let stage = |state, label, detail: &str| Stage {
        state,
        label,
        detail: String::from(detail),
    };
    let (long, count) = (
        "A Stage with a Very Long Name for Its Row",
        "Pass 99, Iteration 999",
    );

    // Hold the Longest Row in the Font of an Active Stage==========================================
    let stages = vec![stage(StageState::Active, long, count)];
    let width = get_progress_width(&stages, &[]);
    assert!(width > DIALOG_MIN_WIDTH);
    assert_eq!(get_progress_width(&[], &[]), DIALOG_MIN_WIDTH);

    // Compare the Place of the Button between Many Lines and One Word and Odd Numbers==============
    let get_place = |status, fraction| {
        let dialog = get_progress_dialog(Progress {
            title: "Title",
            width,
            stages: stages.clone(),
            fraction,
            elapsed: Duration::from_secs(3_599),
            status,
            num_line: 3,
            answers: Some(Answers {
                accept: Answer {
                    label: "Pause",
                    on_press: Some(Message::Pressed),
                },
                cancel: None,
                other: None,
            }),
        });
        let mut window = open(Size::new(900.0, 600.0), dialog);
        assert!(window.find("59:59").is_ok(), "the time in minutes");
        let label = window.find(long).expect("the name").bounds();
        let detail = window.find(count).expect("the count").bounds();
        assert!(label.height < 28.0 && detail.height < 28.0, "one line each");
        assert!(detail.x - label.x - label.width >= 15.0, "a gap between");
        window.find("Pause").expect("the button").bounds()
    };
    let lines = vec![String::from("Error 1.0e-5"); 3];
    let place = get_place(Status::Details(lines), 0.5);
    assert_eq!(place, get_place(Status::Word("Paused"), f64::NAN));
    assert_eq!(place, get_place(Status::Details(Vec::new()), 7.0));
}

#[test]
fn menu_sends_the_choice_and_closes() {
    // Choose an Item and Find the Menu Closed======================================================
    let program = Program::default();
    let mut window = open(Size::new(1512.0, 821.0), program.view());
    assert!(window.find("Dark Theme").is_err(), "the menu starts closed");
    window.click("View").expect("the title");
    window.click("Dark Theme").expect("the item");
    assert!(
        window.find("Dark Theme").is_err(),
        "a choice closes the menu"
    );
    let messages: Vec<Message> = window.into_messages().collect();
    assert!(matches!(
        messages[..],
        [Message::ThemeSelected(ThemeOption::Dark)]
    ));

    // Keep the Menu Open on a Dimmed Item and Send Nothing=========================================
    let mut window = open(Size::new(1512.0, 821.0), program.view());
    window.click("File").expect("the title");
    window.click("Export Results…").expect("the item");
    assert!(window.find("Export Results…").is_ok());
    assert_eq!(window.into_messages().count(), 0);
}

#[test]
fn menu_closes_like_a_native_one() {
    let program = Program::default();
    let mut window = open(Size::new(1512.0, 821.0), program.view());
    let is_open = |window: &mut Simulator<'_, Message>| window.find("New").is_ok();

    // Close with the Title with Escape with a Shortcut and with Another Window=====================
    for way in ["title", "escape", "shortcut", "unfocused"] {
        window.click("File").expect("the title");
        assert!(is_open(&mut window), "{way}");
        match way {
            "title" => drop(window.click("File")),
            "escape" => drop(window.tap_key(keyboard::key::Named::Escape)),
            "shortcut" => drop(window.tap_key(keyboard::Key::Character("n".into()))),
            _ => drop(window.simulate([Event::Window(window::Event::Unfocused)])),
        }
        assert!(!is_open(&mut window), "{way}");
    }

    // Stay Open When the Cursor Leaves=============================================================
    window.click("File").expect("the title");
    let position = Point::new(1400.0, 700.0);
    window.point_at(position);
    let _ = window.simulate([Event::Mouse(mouse::Event::CursorMoved { position })]);
    assert!(is_open(&mut window));

    // Move to the Other Menu with One Click========================================================
    window.click("View").expect("the other title");
    assert!(!is_open(&mut window));
    assert!(window.find("Light Theme").is_ok());

    // Close with a Press on a Tab Which Opens Its Page=============================================
    window.click("Run").expect("the tab");
    assert!(window.find("Light Theme").is_err());
    let mut messages: Vec<Message> = window.into_messages().collect();
    messages.retain(|message| !matches!(message, Message::ViewportChanged(_)));
    assert!(matches!(
        messages[..],
        [Message::DomainSelected(Domain::Run)]
    ));
}

#[test]
fn menu_covers_the_page_and_stays_in_the_window() {
    // Press a Dimmed Item above a Page Which Is One Button=========================================
    let item = MenuItem {
        label: "Dimmed",
        keys: String::new(),
        on_press: None,
        has_divider: false,
    };
    let menu = Menu {
        title: "File",
        items: vec![item],
    };
    let page = button("Page")
        .on_press(Message::Pressed)
        .width(Length::Fill)
        .height(Length::Fill);
    let view = column![get_menu_bar(vec![menu]), page];
    let mut window = open(Size::new(400.0, 300.0), view.into());
    window.click("File").expect("the title");
    window.click("Dimmed").expect("the item");
    assert!(window.find("Dimmed").is_ok(), "the menu stays open");
    assert_eq!(window.into_messages().count(), 0);

    // Open the Last Title of a Narrow Window=======================================================
    let program = Program::default();
    let mut window = open(Size::new(280.0, 400.0), program.view());
    window.click("View").expect("the title");
    let item = window.find("Light Theme").expect("the item").bounds();
    assert!(item.x >= 0.0 && item.x + item.width <= 280.0);
}

#[test]
fn button_answers_only_with_a_message() {
    for (message, count) in [(Some(Message::Pressed), 1), (None, 0)] {
        let view = get_primary_button("Run", message).into();
        let mut window = open(Size::new(200.0, 100.0), view);
        window.click("Run").expect("the button");
        assert_eq!(window.into_messages().count(), count);
    }
}

#[test]
fn side_bar_holds_its_labels_in_a_narrow_window() {
    for width in [320.0, 626.0, 1512.0] {
        let items = [(0, Icon::Box, "Home"), (1, Icon::Cog, "Long Settings")];
        let side_bar = get_side_bar(&items, 0, |_| Message::Pressed);
        let frame = Frame {
            menu_bar: None,
            top_bar: None,
            side_bar: Some(side_bar),
            page: text("Page").into(),
            nav_bar: None,
        };
        let mut window = open(Size::new(width, 300.0), get_frame(frame));
        let label = window.find("Long Settings").expect("the label").bounds();
        let page = window.find("Page").expect("the page").bounds();

        // Leave the Padding of the Button and of the Bar on Both Sides=============================
        assert!(label.height < 20.0, "one line at {width}");
        assert!(label.x >= 13.0 && page.x - label.x - label.width >= 13.0);
        assert!(page.x >= width / 14.0 - 1.0);
    }
}

#[test]
fn a_window_needs_only_a_page() {
    let part = |label| Element::<'_, Message>::from(container(text(label)).center(Length::Fill));
    let bar = |has: bool| has.then(|| container(text("Bar")).height(50.0).into());
    let get_middle = |has_top: bool, has_bottom: bool| {
        let frame = Frame {
            menu_bar: None,
            top_bar: bar(has_top),
            side_bar: None,
            page: part("Page"),
            nav_bar: bar(has_bottom),
        };
        let mut window = open(Size::new(400.0, 300.0), get_frame(frame));
        let bounds = window.find("Page").expect("the page").bounds();
        bounds.center().y
    };
    assert!((get_middle(false, false) - 150.0).abs() < 1.0);
    assert!((get_middle(true, false) - 175.0).abs() < 1.0);
    assert!((get_middle(false, true) - 125.0).abs() < 1.0);
}

#[test]
fn a_switch_fits_its_longest_label() {
    // Measure the Labels on Their Own and Then the Segments That Hold Them=========================
    let get_segments = |labels: [&str; 2]| {
        let natural = labels.map(|label| {
            let view = text(label.to_owned()).size(16).font(fonts::REGULAR);
            let mut window = open(Size::new(900.0, 100.0), view.into());
            let found = window.find(label).expect("the label");
            found.bounds().width
        });
        let items = labels.map(|label| (label == labels[1], label.to_owned()));
        let view = get_segmented_pill(&items, false, |_| Message::Pressed);
        let mut window = open(Size::new(900.0, 100.0), view);
        // Add the Margin of 10 on Each Side of a Label to Get Its Segment==========================
        let segments = labels.map(|label| {
            let label = window.find(label).expect("the segment").bounds();
            label.expand([0.0, 10.0])
        });
        (natural[0].max(natural[1]), segments)
    };

    // Keep the Narrowest Width for Short Labels====================================================
    let (_, short) = get_segments(["2D", "3D"]);
    assert!(
        short
            .iter()
            .all(|segment| (segment.width - 44.0).abs() < 0.1)
    );

    // Give Every Segment the Room of the Longest Label=============================================
    for labels in [
        ["Gear", "Wave"],
        ["On", "Every Second Step"],
        ["Largest Principal Stress", "Sum"],
    ] {
        let (longest, [first, second]) = get_segments(labels);
        assert!((first.width - second.width).abs() < 0.1, "{labels:?}");
        let margin = (first.width - longest) / 2.0;
        assert!((10.0..11.0).contains(&margin), "{labels:?} has {margin}");
        assert!((second.x - first.x - first.width).abs() < 0.1, "{labels:?}");
    }
}

#[test]
fn a_tooltip_fits_its_text() {
    // Measure the Box between the Borders Which Are Darker Than the Shadow=========================
    let border = get_menu_style(&Theme::Light).border.color.into_rgba8()[0];
    let (width, height) = (900, 400);
    let size = Size::new(width as f32, height as f32);
    let _ = open(size, text("").into());
    let get_box = |get_view: &dyn Fn() -> Element<'static, Message>| {
        let mut renderer = iced_test::futures::futures::executor::block_on(
            <iced::Renderer as Headless>::new(fonts::REGULAR, 16.into(), Some("tiny-skia")),
        )
        .expect("the renderer");
        let mut draw = |cursor: mouse::Cursor| {
            let view = container(get_view()).center(Length::Fill);
            let mut window = UserInterface::build(view, size, Cache::new(), &mut renderer);
            let position = Point::ORIGIN;
            let event = Event::Mouse(mouse::Event::CursorMoved { position });
            let clipboard = &mut clipboard::Null;
            let _ = window.update(&[event], cursor, &mut renderer, clipboard, &mut Vec::new());
            let style = renderer::Style {
                text_color: Color::BLACK,
            };
            window.draw(&mut renderer, &Theme::Light, &style, cursor);
            renderer.screenshot(Size::new(width, height), 1.0, Color::WHITE)
        };
        let resting = draw(mouse::Cursor::Unavailable);
        let hovered = draw(mouse::Cursor::Available(Point::new(450.0, 200.0)));
        let (mut columns, mut rows) = (Vec::new(), Vec::new());
        for (index, (a, b)) in resting.chunks(4).zip(hovered.chunks(4)).enumerate() {
            if a != b && b[0] <= border + 16 {
                columns.push(index % width as usize);
                rows.push(index / width as usize);
            }
        }
        let get_length = |places: Vec<usize>| {
            let last = places.iter().max().expect("the tooltip opens");
            (last - places.iter().min().expect("the tooltip opens") + 1) as f32
        };
        (get_length(columns), get_length(rows))
    };
    let get_text_width = |sentence: &'static str| {
        let view = text(sentence).size(14.4).font(fonts::REGULAR);
        let mut window = open(size, view.into());
        window.find(sentence).expect("the text").bounds().width
    };

    // Leave Only the Margin beside a Short Sentence================================================
    for sentence in ["Undo", "Fit the model to the view."] {
        let expected = get_text_width(sentence) + 2.0 * FORM_GAP;
        for (found, _) in [
            get_box(&|| get_tip(text("Here").into(), sentence)),
            get_box(&|| get_info_icon("A", vec![sentence.to_owned()])),
        ] {
            assert!((found - expected).abs() < 2.0, "{sentence} {found}");
        }
    }

    // Wrap a Long Sentence at the Widest Box=======================================================
    let sentence = "Reset every value of this card to its first value, \
                    and keep the values of every other card in the program.";
    let short = get_box(&|| get_tip(text("Here").into(), "Undo"));
    let long = get_box(&|| get_tip(text("Here").into(), sentence));
    let info = get_box(&|| get_info_icon("A", vec![sentence.to_owned()]));
    assert!((230.0..=289.0).contains(&long.0), "{long:?}");
    assert!((340.0..=433.0).contains(&info.0), "{info:?}");
    assert!(long.1 > short.1 + 30.0, "the sentence wraps");
}

#[test]
fn form_keeps_its_narrowest_width() {
    // Leave the Plot Less Room Than It Asks For====================================================
    let part = |label| container(text(label)).center(Length::Fill).into();
    for width in [1000.0, 1200.0, 1512.0] {
        let page: Element<'_, Message> = get_page_row(part("Form"), part("Plot"));
        let mut window = open(Size::new(width, 700.0), page);
        let form = window.find("Form").expect("the form").bounds().center().x;
        let plot = window.find("Plot").expect("the plot").bounds().center().x;
        let form_width = 2.0 * (form - PAGE_MIN_GAP);
        assert!((form_width - FORM_MIN_WIDTH).abs() < 1.0, "{form_width}");
        assert!(plot > form, "the plot is on the right");
    }
}

#[test]
fn boxes_keep_digits_and_refuse_wrong_texts() {
    let to_si = |value: f64| value * 1e-3;
    let to_unit = |value: f64| value / 1e-3;
    let stored = 0.050_000_4;

    // Keep Every Digit When the Text Is Unchanged and Take a New Text as Typed=====================
    assert_eq!(
        validate_positive_float("50.0004", stored, to_si, to_unit).0,
        stored
    );
    assert_eq!(
        validate_positive_float("20", stored, to_si, to_unit).1,
        "20.000"
    );
    for wrong in ["-1", "abc", "inf", "NaN", ""] {
        assert_eq!(
            validate_positive_float(wrong, stored, to_si, to_unit).0,
            stored
        );
    }
    assert_eq!(validate_fraction("1.5", 0.25).0, 0.25);
    assert_eq!(validate_float_range("0", 0.25, 0.0, 1.0).0, 0.25);
    assert_eq!(validate_float_range("1", 0.25, 0.0, 1.0).0, 1.0);
    assert_eq!(
        validate_positive_float("0", stored, to_si, to_unit).0,
        stored
    );
    assert_eq!(
        validate_non_negative_float("0", stored, to_si, to_unit).0,
        0.0
    );
    assert_eq!(
        validate_integer_input("99", 8_u32, 3, 24),
        (24, String::from("24"))
    );
    assert_eq!(
        validate_integer_input("x", 8_u32, 3, 24),
        (8, String::from("8"))
    );
    // Show Exactly What Is Kept in Every Unit======================================================
    for (value, unit, text) in [
        (0.048, 1e-3, "48.000"),
        (48.0007 * 1e-3, 1e-3, "48.0007"),
        (0.29 + 1e-16, 1.0, "0.290"),
        (1e-4, 1.0, "0.0001"),
        (1.234e-9, 1.0, "1.234e-9"),
        (0.0, 1.0, "0.000"),
        (-2.5, 1.0, "-2.500"),
        (2e6, 1.0, "2000000.000"),
        (0.048_000_7, 0.0254, "1.889791338582677"),
    ] {
        assert_eq!(get_unit_text(value, unit), text);
        let read = |value| value * unit;
        let (kept, shown) =
            validate_si_float(text, 7.0, read, |value| value / unit, f64::is_finite);
        assert!((kept - value).abs() <= 1e-15 * value.abs(), "{text}");
        assert_eq!(shown, text);
    }
    assert_eq!(get_unit_text(f64::INFINITY, 1.0), "inf");
    assert_eq!(get_rounded_text(0.048_000_7, 1e-3), "48.001");
    assert_eq!(validate_integer_input("5", 3_u32, 10, 1).0, 1);
}

#[test]
fn hover_never_hides_the_selection() {
    for option in [ThemeOption::Light, ThemeOption::Dark] {
        let theme = option.resolve(Mode::None);
        let get = |is_active, status| style::get_nav_button_style(is_active)(&theme, status);
        let selected = get(true, button::Status::Active);
        assert_eq!(selected, get(true, button::Status::Hovered));
        assert_ne!(selected, get(false, button::Status::Hovered));
        assert_ne!(
            get(false, button::Status::Active),
            get(false, button::Status::Hovered)
        );
    }
}

#[test]
fn messages_are_readable_in_both_themes() {
    for option in [ThemeOption::Light, ThemeOption::Dark] {
        let theme = option.resolve(Mode::None);
        let palette = theme.extended_palette();
        let card = palette.background.base.color;
        let notice = palette.danger.weak;
        for (name, text, surface) in [
            ("error", palette.danger.base.color, card),
            ("red text", theme.palette().danger, card),
            ("warning", palette.warning.strong.color, card),
            ("red notice", notice.text, notice.color),
        ] {
            let contrast = text.relative_contrast(surface);
            assert!(contrast >= 4.5, "{name} in {option:?}: {contrast}");
        }
    }
}

#[test]
fn accents_are_readable_in_both_themes() {
    // Lay a Tint over the Surface behind It========================================================
    let get_fill = |style: button::Style, surface: Color| {
        let Some(Background::Color(fill)) = style.background else {
            panic!("a button without a fill");
        };
        let mix = |top: f32, below: f32| top * fill.a + below * (1.0 - fill.a);
        Color::from_rgb(
            mix(fill.r, surface.r),
            mix(fill.g, surface.g),
            mix(fill.b, surface.b),
        )
    };
    for (option, accent) in [ThemeOption::Light, ThemeOption::Dark]
        .into_iter()
        .flat_map(|option| [Accent::Blue, Accent::Purple].map(|accent| (option, accent)))
    {
        let theme = option.resolve_with(accent, Mode::None);
        let card = theme.palette().background;
        let check = |name: &str, color: Color, surface: Color, least: f32| {
            let contrast = color.relative_contrast(surface);
            assert!(
                contrast >= least,
                "{name}, {accent:?} in {option:?}: {contrast}"
            );
        };

        // Check the Texts on the Cards the Selected Labels and the Main Button=====================
        check("text", get_accent_text(&theme), card, 4.5);
        for surface in [card, get_window_color(&theme)] {
            let style = get_nav_button_style(true)(&theme, button::Status::Active);
            check("label", style.text_color, get_fill(style, surface), 4.5);
        }
        let get_button = |status| get_primary_button_style(&theme, status);
        for status in [
            button::Status::Active,
            button::Status::Hovered,
            button::Status::Pressed,
        ] {
            let style = get_button(status);
            check("button", style.text_color, get_fill(style, card), 4.5);
        }
        assert_ne!(
            get_button(button::Status::Active).background,
            get_button(button::Status::Hovered).background
        );

        // Check the Fill of Sliders Switches and Borders===========================================
        check("fill", theme.palette().primary, card, 3.0);
    }
}

#[test]
fn accent_is_blue_until_a_program_chooses_one() {
    let mut gallery = Gallery::default();
    for option in [ThemeOption::Light, ThemeOption::Dark] {
        let blue = option.resolve_with(Accent::default(), Mode::None);
        let purple = option.resolve_with(Accent::Purple, Mode::None);
        assert_eq!(option.resolve(Mode::None), blue);
        assert_ne!(blue.palette().primary, purple.palette().primary);
        assert_ne!(get_accent_text(&blue), get_accent_text(&purple));
    }
    let light = ThemeOption::Light.resolve(Mode::None);
    assert_eq!(light.palette().primary, color!(0x2563EB));

    // Choose the Accent in the Program and Keep It after a Restart=================================
    let purple = ThemeOption::System.resolve_with(Accent::Purple, Mode::None);
    for message in [Message::AccentSelected(Accent::Purple), Message::Restarted] {
        let _ = gallery.update(gudget_gallery::Message::ProgramChanged(message));
        assert_eq!(gallery.program.theme(), purple);
        assert_eq!(gallery.theme(), purple);
    }
}

#[test]
fn system_theme_follows_the_system() {
    let get_window = |option: ThemeOption| get_window_color(&option.resolve(Mode::None));
    assert_ne!(
        get_window(ThemeOption::Light),
        get_window(ThemeOption::Dark)
    );
    for (mode, option) in [
        (Mode::Light, ThemeOption::Light),
        (Mode::Dark, ThemeOption::Dark),
        (Mode::None, ThemeOption::Dark),
    ] {
        assert_eq!(
            ThemeOption::System.resolve(mode),
            option.resolve(Mode::None)
        );
    }
}

#[test]
fn a_note_stack_joins_its_lines() {
    let size = Size::new(300.0, 200.0);
    let mut single = open(size, get_note_stack(&["One"]));
    let one = single.find("One").expect("one").bounds();
    let mut stacked = open(size, get_note_stack(&["One", "Two"]));
    let two = stacked.find("One\nTwo").expect("two").bounds();
    assert!(two.height > one.height, "{one:?} {two:?}");
}
