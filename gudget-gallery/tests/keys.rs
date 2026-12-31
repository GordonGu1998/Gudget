//==================================================================================================
// Import
//==================================================================================================
// Import the Widgets under Test====================================================================
use gudget::button::get_primary_button;
use gudget::color::{ColorEvent, ColorPicker};
use gudget::date::{Date, DatePicker};
use gudget::dialog::{Answer, Answers, get_dialog_layers, get_message_dialog};
use gudget::entry::confirm_text;
use gudget::fonts;
use gudget::form::{get_text_area, get_text_box};
use gudget::page::{Frame, get_frame};

// Import Components from the Iced Library==========================================================
use iced::advanced::widget::operation::{Operation, Outcome, focusable::focus_next};
use iced::event::Status;
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::widget::{Space, column, container, scrollable, text_editor};
use iced::{Element, Event, Point, Settings, Size, Task, Vector, mouse};

// Import the Window without a Screen===============================================================
use iced_test::Simulator;
use iced_test::core::{clipboard, renderer::Headless};
use iced_test::futures::futures::{StreamExt, executor::block_on};
use iced_test::runtime::{Action, UserInterface, task::into_stream, user_interface::Cache};
use iced_test::simulator::{click, tap_key};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of the Window and a Space That Pushes the Next Box outside=======================
const WINDOW: Size = Size::new(500.0, 400.0);
const FAR: f32 = 1000.0;

//==================================================================================================
// State
//==================================================================================================
// Declare What the Widgets of a Test Window Send===================================================
#[derive(Debug, Clone, PartialEq)]
enum Sent {
    // Define the Text Typed into a Box with a Number===============================================
    Typed(usize, String),

    // Define the Number of a Box Whose Text Is Confirmed===========================================
    Confirmed(usize),

    // Define an Action in the Text Box with Several Lines==========================================
    Edited(text_editor::Action),

    // Define an Event of the Color Picker==========================================================
    Mixed(ColorEvent),

    // Define the Answer to a Dialog================================================================
    Answered,
}

// Declare What Builds the View of a Window=========================================================
type View<'a> = &'a dyn Fn() -> Element<'static, Sent>;

//==================================================================================================
// Helper Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_box
//   Description: Get a text box that tells its number when its text changes.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_box<'a>(number: usize, value: &'a str) -> Element<'a, Sent> {
    get_text_box("", value)
        .on_input(move |text| Sent::Typed(number, text))
        .on_submit(Sent::Confirmed(number))
        .into()
}

//==================================================================================================
// Function Name: get_window
//   Description: Get a window with a scrolled page in the layers of a whole program.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_window<'a>(page: impl Into<Element<'a, Sent>>) -> Element<'a, Sent> {
    let window = get_frame(Frame {
        menu_bar: None,
        top_bar: None,
        side_bar: None,
        page: scrollable(page).into(),
        nav_bar: None,
    });
    get_dialog_layers(window, Vec::new())
}

//==================================================================================================
// Function Name: open
//   Description: Open a view in a window without a screen.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn open(view: Element<'_, Sent>) -> Simulator<'_, Sent> {
    let settings = Settings {
        default_font: fonts::REGULAR,
        fonts: fonts::BYTES.map(Into::into).to_vec(),
        ..Settings::default()
    };
    Simulator::with_size(settings, WINDOW, view)
}

//==================================================================================================
// Function Name: press_tab
//   Description: Press the Tab key with modifiers and tell whether the window has used it.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn press_tab(window: &mut Simulator<'_, Sent>, held: Modifiers) -> Status {
    let events = tap_key(Named::Tab, Some("\t".into())).map(|mut event| {
        if let Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. }) = &mut event {
            *modifiers = held;
        }
        event
    });
    window.simulate(events.collect::<Vec<_>>())[0]
}

//==================================================================================================
// Function Name: type_seven
//   Description: Type a digit and get everything the window has sent.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn type_seven(mut window: Simulator<'_, Sent>) -> Vec<Sent> {
    let key = Key::Character("7".into());
    let _ = window.simulate(tap_key(key, Some("7".into())).collect::<Vec<_>>());
    window.into_messages().collect()
}

//==================================================================================================
// Function Name: assert_shown
//   Description: Check that the whole text of a box is in the window.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn assert_shown(window: &mut Simulator<'_, Sent>, value: &str) {
    let found = window.find(value).expect(value);
    let shown = found.visible_bounds().expect("a place in the window");
    assert!(shown.height > found.bounds().height - 0.5, "{value}");
}

//==================================================================================================
// Function Name: type_space
//   Description: Type a space into the box with the cursor.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn type_space(window: &mut Simulator<'_, Sent>) {
    let _ = window.simulate(tap_key(Named::Space, Some(" ".into())).collect::<Vec<_>>());
}

//==================================================================================================
// Function Name: count_confirmed
//   Description: Count how often a window has confirmed a text.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn count_confirmed(window: Simulator<'_, Sent>) -> usize {
    let sent = window.into_messages();
    sent.filter(|sent| matches!(sent, Sent::Confirmed(_)))
        .count()
}

//==================================================================================================
// Function Name: get_renderer
//   Description: Get the renderer of a window which outlives its view.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_renderer() -> iced::Renderer {
    let renderer = <iced::Renderer as Headless>::new(fonts::REGULAR, 16.into(), None);
    block_on(renderer).expect("the renderer")
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn tab_moves_between_text_boxes() {
    let area = text_editor::Content::new();
    let view = || {
        get_window(column![
            get_box(0, "first"),
            get_text_box("", "fixed"),
            Space::new().height(FAR),
            get_box(1, "second"),
            get_text_box("", "last"),
        ])
    };
    let (next, back) = (Modifiers::empty(), Modifiers::SHIFT);
    let seven = |number| vec![Sent::Typed(number, String::from("7"))];

    // Replace the Text of the Next Box and Pass over the Boxes That Take No Text===================
    for (keys, number) in [
        (vec![next], 0),
        (vec![next, next], 1),
        (vec![next, next, next], 0),
        (vec![back], 1),
        (vec![back, back], 0),
        (vec![next, back], 1),
    ] {
        let mut window = open(view());
        for &held in &keys {
            let _ = press_tab(&mut window, held);
        }

        assert_shown(&mut window, ["first", "second"][number]);
        assert_eq!(type_seven(window), seven(number), "{keys:?}");
    }

    // Stay at the Only Box Instead of Showing One That Takes No Text===============================
    let mut window = open(get_window(column![
        get_box(0, "first"),
        Space::new().height(FAR),
        get_text_box("", "fixed"),
    ]));
    let _ = press_tab(&mut window, next);
    let _ = press_tab(&mut window, next);
    assert_shown(&mut window, "first");

    // Show a Box inside a Scrolled Part of a Scrolled Page=========================================
    let part = scrollable(column![Space::new().height(FAR), get_box(0, "first")]);
    let mut window = open(get_window(column![
        Space::new().height(FAR),
        container(part).height(FAR / 10.0),
        Space::new().height(FAR),
    ]));
    let _ = press_tab(&mut window, next);
    assert_shown(&mut window, "first");

    // Leave the Shortcuts with Another Modifier to the Program=====================================
    let mut window = open(view());
    let _ = press_tab(&mut window, next);
    let _ = press_tab(&mut window, Modifiers::CTRL);
    assert_eq!(type_seven(window), seven(0));

    // Leave a Text with Several Lines without Writing into It======================================
    let mut window = open(get_window(column![
        get_text_area(&area, "Notes", 100.0, Sent::Edited),
        get_box(0, "first"),
    ]));
    let _ = press_tab(&mut window, next);
    let _ = press_tab(&mut window, next);
    assert_eq!(type_seven(window), seven(0));

    // Do Nothing in a Window without a Box to Type Into============================================
    let mut window = open(get_window(get_text_box("", "fixed")));
    let _ = press_tab(&mut window, next);
    assert!(type_seven(window).is_empty());
}

#[test]
fn tab_confirms_a_changed_text() {
    let view = || {
        get_window(column![
            get_box(0, "first"),
            get_text_box("", "loose").on_input(|text| Sent::Typed(2, text)),
            get_box(1, "second"),
        ])
    };
    let get_confirmed = |keys: &[Named]| {
        let mut window = open(view());
        window.click("first").expect("the box");
        for &key in keys {
            let letter = (key == Named::Space).then(|| " ".into());
            let _ = window.simulate(tap_key(key, letter).collect::<Vec<_>>());
        }
        let sent = window.into_messages();
        sent.filter(|sent| matches!(sent, Sent::Confirmed(_)))
            .collect::<Vec<_>>()
    };
    let (tab, letter, delete) = (Named::Tab, Named::Space, Named::Backspace);
    let first = Sent::Confirmed(0);

    // Confirm a Changed Text Once and Leave the Others Alone=======================================
    assert_eq!(get_confirmed(&[letter, tab]), std::slice::from_ref(&first));
    assert_eq!(
        get_confirmed(&[letter, tab, tab, tab]),
        std::slice::from_ref(&first)
    );
    assert!(get_confirmed(&[tab, tab, tab]).is_empty());
    assert!(get_confirmed(&[letter, delete, tab]).is_empty());
    assert_eq!(
        get_confirmed(&[letter, Named::Enter, tab]),
        std::slice::from_ref(&first)
    );

    // Confirm Every Box in Turn and Pass a Box without an Answer to Enter==========================
    let sent = get_confirmed(&[letter, tab, letter, tab, letter, tab]);
    assert_eq!(sent, [first.clone(), Sent::Confirmed(1)]);
}

#[test]
fn leaving_a_box_confirms_its_text() {
    let far = || Space::new().height(FAR);
    let page = || get_window(column![get_box(0, "first"), get_box(1, "second"), far()]);

    // Confirm Once by a Press Elsewhere and Not by One in the Same Box=============================
    let (letter, delete) = (Named::Space, Named::Backspace);
    for (label, keys, count) in [
        ("second", vec![letter], 1),
        ("second", vec![letter, delete], 0),
        ("second", vec![], 0),
        ("first", vec![letter], 0),
    ] {
        let mut window = open(page());
        let place = window.find(label).expect(label).bounds().center();
        window.click("first").expect("the box");
        for &key in &keys {
            let text = (key == letter).then(|| " ".into());
            let _ = window.simulate(tap_key(key, text).collect::<Vec<_>>());
        }
        for _ in 0..2 {
            window.point_at(place);
            let _ = window.simulate(click());
        }
        assert_eq!(count_confirmed(window), count, "{label} {keys:?}");
    }

    // Confirm the Text before the Button Pressed Next Does Its Work================================
    let button = get_primary_button("Run", Some(Sent::Answered));
    let mut window = open(get_window(column![get_box(0, "first"), button]));
    window.click("first").expect("the box");
    type_space(&mut window);
    window.click("Run").expect("the button");
    let sent = window.into_messages().skip(1).collect::<Vec<_>>();
    assert_eq!(sent, [Sent::Confirmed(0), Sent::Answered]);

    // Find the Box Where a Scrolled Page Shows It==================================================
    for (up, count) in [(0.0, 0), (30.0, 1)] {
        let mut window = open(get_window(column![far(), get_box(0, "first"), far()]));
        let _ = press_tab(&mut window, Modifiers::empty());
        let found = window.find("first").expect("the box");
        let place = found.visible_bounds().expect("a place in the window");
        type_space(&mut window);
        window.point_at(place.center() - Vector::new(0.0, up));
        let _ = window.simulate(click());
        assert_eq!(count_confirmed(window), count, "{up}");
    }

    // Confirm the Code of a Color by a Press Outside Its Card======================================
    let picker = ColorPicker::new([1, 2, 3]);
    let mut window = open(get_window(picker.get_view(Sent::Mixed)));
    window.click("#010203").expect("the color");
    let _ = press_tab(&mut window, Modifiers::empty());
    type_space(&mut window);
    window.point_at(Point::new(WINDOW.width - 5.0, WINDOW.height - 5.0));
    let _ = window.simulate(click());
    let last = window.into_messages().last();
    assert_eq!(last, Some(Sent::Mixed(ColorEvent::CodeSubmitted)));
}

#[test]
fn escape_brings_the_last_text_back() {
    // Write the Earlier Text and Leave the Box without Confirming==================================
    for (value, hint) in [("first", "Hint"), ("", "Hint"), ("", ""), ("Hint", "Hint")] {
        let input = get_text_box(hint, value)
            .on_input(|text| Sent::Typed(0, text))
            .on_submit(Sent::Confirmed(0));
        let mut window = open(get_window(input));
        let _ = press_tab(&mut window, Modifiers::empty());
        type_space(&mut window);
        type_space(&mut window);
        let _ = window.simulate(tap_key(Named::Escape, None).collect::<Vec<_>>());
        type_space(&mut window);
        let sent = window.into_messages().skip(2).collect::<Vec<_>>();
        assert_eq!(
            sent,
            [Sent::Typed(0, String::from(value))],
            "{value} {hint}"
        );
    }

    // Leave Another Box Alone to Which the Program Has Moved the Cursor============================
    let mut renderer = get_renderer();
    let view = get_window(column![get_box(0, "first"), get_box(1, "second")]);
    let mut window = UserInterface::build(view, WINDOW, Cache::new(), &mut renderer);
    let mut sent = Vec::new();
    for key in [Named::Tab, Named::Space, Named::Escape] {
        if key == Named::Escape {
            let mut search = focus_next::<()>();
            window.operate(&renderer, &mut search);
            if let Outcome::Chain(mut step) = search.finish() {
                window.operate(&renderer, step.as_mut());
            }
        }
        let letter = (key == Named::Space).then(|| " ".into());
        let events = tap_key(key, letter).collect::<Vec<_>>();
        let cursor = mouse::Cursor::Unavailable;
        let clipboard = &mut clipboard::Null;
        let _ = window.update(&events, cursor, &mut renderer, clipboard, &mut sent);
    }
    assert_eq!(sent.len(), 1, "{sent:?}");

    // Send Nothing for a Text Which Is Unchanged or Confirmed Already==============================
    for key in [Named::Shift, Named::Enter] {
        let mut window = open(get_window(get_box(0, "first")));
        let _ = press_tab(&mut window, Modifiers::empty());
        if key == Named::Enter {
            type_space(&mut window);
        }
        for key in [key, Named::Escape] {
            let _ = window.simulate(tap_key(key, None).collect::<Vec<_>>());
        }
        let last = window.into_messages().last();
        assert_eq!(last, (key == Named::Enter).then_some(Sent::Confirmed(0)));
    }
}

#[test]
fn a_program_confirms_an_open_box() {
    let mut renderer = get_renderer();
    let picker = ColorPicker::new([1, 2, 3]);
    let code = Sent::Mixed(ColorEvent::CodeSubmitted);
    let views: [(View<'_>, bool, Sent); 2] = [
        (
            &|| get_window(get_box(0, "first")),
            false,
            Sent::Confirmed(0),
        ),
        (&|| get_window(picker.get_view(Sent::Mixed)), true, code),
    ];
    for (view, is_card, message) in views {
        for is_typed in [true, false] {
            let mut window = UserInterface::build(view(), WINDOW, Cache::new(), &mut renderer);
            let mut press = |events: Vec<Event>, place: Point| {
                let cursor = mouse::Cursor::Available(place);
                let clipboard = &mut clipboard::Null;
                let _ = window.update(&events, cursor, &mut renderer, clipboard, &mut Vec::new());
            };
            if is_card {
                let place = open(view()).find("#010203").expect("the color").bounds();
                press(click().collect(), place.center());
            }
            press(tap_key(Named::Tab, None).collect(), Point::ORIGIN);
            if is_typed {
                press(
                    tap_key(Named::Space, Some(" ".into())).collect(),
                    Point::ORIGIN,
                );
            }

            // Run the Task Twice as the Window of a Program Does===================================
            for is_first in [true, false] {
                let task = confirm_text::<Sent>().chain(Task::done(Sent::Answered));
                let mut stream = into_stream(task).expect("the task");
                let mut sent = Vec::new();
                while let Some(action) = block_on(stream.next()) {
                    match action {
                        Action::Widget(mut operation) => {
                            window.operate(&renderer, operation.as_mut());
                            let _ = operation.finish();
                        }
                        Action::Output(message) => sent.push(message),
                        _ => {}
                    }
                }
                let is_sent = is_typed && is_first;
                let expected = is_sent.then(|| message.clone()).into_iter();
                assert_eq!(sent, expected.chain([Sent::Answered]).collect::<Vec<_>>());
            }
        }
    }
}

#[test]
fn tab_stays_in_what_is_on_top() {
    // Keep the Cursor Away from the Window behind a Dialog=========================================
    let dialog = || {
        let answers = Answers {
            accept: Answer {
                label: "OK",
                on_press: Some(Sent::Answered),
            },
            cancel: None,
            other: None,
        };
        get_message_dialog("Title", String::from("Detail"), answers)
    };
    let page = || get_window(get_box(0, "first"));
    let mut window = open(get_dialog_layers(page(), vec![dialog()]));
    let status = press_tab(&mut window, Modifiers::empty());
    assert_eq!(status, Status::Ignored);

    // Move between the Boxes of the Layer on Top===================================================
    let mut window = open(get_dialog_layers(page(), vec![get_box(1, "second")]));
    let _ = press_tab(&mut window, Modifiers::empty());
    assert_eq!(type_seven(window), [Sent::Typed(1, String::from("7"))]);

    // Type into the Open Card of a Color and Not into the Window below It==========================
    let picker = ColorPicker::new([1, 2, 3]);
    let mut window = open(get_window(column![
        picker.get_view(Sent::Mixed),
        get_box(0, "first"),
    ]));
    window.click("#010203").expect("the color");
    let _ = press_tab(&mut window, Modifiers::empty());
    let key = Key::Character("7".into());
    let _ = window.simulate(tap_key(key, Some("7".into())).collect::<Vec<_>>());
    let _ = press_tab(&mut window, Modifiers::empty());
    let sent = window.into_messages().collect::<Vec<_>>();
    let typed = Sent::Mixed(ColorEvent::CodeChanged(String::from("7")));
    assert_eq!(sent, [typed, Sent::Mixed(ColorEvent::CodeSubmitted)]);

    // Keep the Cursor Away from the Window below an Open Card without a Box========================
    let day = Date::new(2026, 12, 31).expect("the date");
    let picker = DatePicker::new(None, day);
    let mut window = open(get_window(column![
        picker.get_view(|_| Sent::Answered),
        get_box(0, "first"),
    ]));
    window.click("Choose a Date").expect("the box");
    let _ = press_tab(&mut window, Modifiers::empty());
    assert!(type_seven(window).is_empty());
}
