//==================================================================================================
// Import
//==================================================================================================
// Import the Counts of Colors======================================================================
use std::collections::HashMap;

// Import the Widgets under Test====================================================================
use gudget::choice::{get_radio_group, get_switch};
use gudget::color::{ColorEvent, ColorPicker};
use gudget::date::{Date, DateEvent, DatePicker};
use gudget::form::{
    FORM_ROW_HEIGHT, FieldText, SliderScale, get_decimal_slider_group, get_form,
    get_search_dropdown, get_text_area, get_unit_dropdown,
};
use gudget::pill::get_corner_menu;
use gudget::progress::get_progress_bar;
use gudget::theme::{Accent, ThemeOption};
use gudget::{Icon, fonts};

// Import Components from the Iced Library==========================================================
use iced::advanced::renderer;
use iced::keyboard::key::Named;
use iced::widget::{Space, column, combo_box, container, text, text_editor};
use iced::{
    Color, Element, Event, Length, Point, Rectangle, Settings, Size, Theme, Vector, mouse,
    theme::Mode,
};

// Import the Window without a Screen===============================================================
use iced_test::Simulator;
use iced_test::core::{clipboard, renderer::Headless};
use iced_test::futures::futures::executor::block_on;
use iced_test::runtime::{UserInterface, user_interface::Cache};
use iced_test::simulator::click;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Options of the Lists and a Place on the Box Which Opens Them==========================
const METALS: [&str; 3] = ["Steel", "Titanium", "Bronze"];
const LIST_BOX: Point = Point::new(40.0, 16.0);

//==================================================================================================
// Helper Functions
//==================================================================================================
//==================================================================================================
// Function Name: open
//   Description: Open a view of a given size in a window without a screen.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn open<'a, Message>(size: (f32, f32), view: Element<'a, Message>) -> Simulator<'a, Message> {
    let settings = Settings {
        default_font: fonts::REGULAR,
        fonts: fonts::BYTES.map(Into::into).to_vec(),
        ..Settings::default()
    };
    Simulator::with_size(settings, Size::new(size.0, size.1), view)
}

//==================================================================================================
// Function Name: get_date
//   Description: Get a date which exists.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_date(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("the date")
}

//==================================================================================================
// Function Name: find
//   Description: Find where a text of a window stands.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn find<Message>(window: &mut Simulator<'_, Message>, label: &str) -> Rectangle {
    window.find(label).expect(label).bounds()
}

//==================================================================================================
// Function Name: point
//   Description: Move the mouse to a place and hand an event over there.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn point<Message>(window: &mut Simulator<'_, Message>, place: Point, event: mouse::Event) {
    window.point_at(place);
    let _ = window.simulate([
        Event::Mouse(mouse::Event::CursorMoved { position: place }),
        Event::Mouse(event),
    ]);
}

//==================================================================================================
// Function Name: get_row_colors
//   Description: Draw an open list and get the colors in the row of its first option.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_row_colors(view: Element<'_, &'static str>, theme: &Theme) -> Vec<[u8; 3]> {
    let size = Size::new(300.0, 300.0);
    let renderer = <iced::Renderer as Headless>::new(fonts::REGULAR, 16.into(), None);
    let mut renderer = block_on(renderer).expect("the renderer");
    let mut window = UserInterface::build(view, size, Cache::new(), &mut renderer);
    let cursor = mouse::Cursor::Available(LIST_BOX);
    let clipboard = &mut clipboard::Null;
    for event in click() {
        let _ = window.update(&[event], cursor, &mut renderer, clipboard, &mut Vec::new());
    }
    let style = renderer::Style {
        text_color: theme.palette().text,
    };
    window.draw(&mut renderer, theme, &style, cursor);
    let background = theme.palette().background;
    let picture = renderer.screenshot(Size::new(600, 600), 2.0, background);
    (90..118)
        .flat_map(|y| (24..110).map(move |x| (y * 600 + x) * 4))
        .map(|start| [picture[start], picture[start + 1], picture[start + 2]])
        .collect()
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn dates_match_known_days() {
    // Compare with Days Counted Elsewhere and with Their Days of the Week==========================
    for ((year, month, day), days, weekday) in [
        ((1970, 1, 1), 0, 4),
        ((2000, 2, 29), 11_016, 2),
        ((2026, 12, 30), 20_817, 3),
        ((1969, 12, 31), -1, 3),
    ] {
        let date = get_date(year, month, day);
        assert_eq!(date.to_unix_days(), days);
        assert_eq!(Date::from_unix_days(days), date);
        assert_eq!(date.get_weekday(), weekday);
    }

    // Go through Every Day of Four Centuries=======================================================
    let mut last = Date::from_unix_days(-80_000);
    for days in -79_999..80_000 {
        let date = Date::from_unix_days(days);
        assert!(date > last && date.to_unix_days() == days);
        assert!(Date::new(date.year(), date.month(), date.day()) == Some(date));
        last = date;
    }

    // Refuse a Day That Does Not Exist and Stay inside the Calendar================================
    for (year, month, day) in [
        (2100, 2, 29),
        (2026, 13, 1),
        (2026, 4, 31),
        (0, 1, 1),
        (1, 1, 0),
    ] {
        assert_eq!(Date::new(year, month, day), None);
    }
    assert_eq!(Date::from_unix_days(i64::MIN).to_string(), "0001-01-01");
    assert_eq!(Date::from_unix_days(i64::MAX).to_string(), "9999-12-31");
}

#[test]
fn date_picker_shows_a_month_and_takes_a_day() {
    let today = get_date(2026, 12, 30);

    // Find the First Day under Its Name Whichever Day a Week Starts On=============================
    let pickers = [
        DatePicker::new(None, today),
        DatePicker::new(None, today).starting_on_monday(),
    ];
    let columns = pickers.map(|picker| {
        let mut window = open((400.0, 500.0), picker.get_view(|event| event));
        assert!(window.find("December 2026").is_err(), "it starts closed");
        window.click("Choose a Date").expect("the box");
        let (name, first) = (find(&mut window, "Tu"), find(&mut window, "1"));
        assert!((name.center_x() - first.center_x()).abs() < 1.0);
        assert!(find(&mut window, "31").y > first.y);
        name.center_x()
    });
    assert!(columns[0] > columns[1]);

    // Stay Open for Another Month and Close with a Day=============================================
    let mut picker = DatePicker::new(Some(get_date(2026, 1, 31)), today);
    let mut window = open((400.0, 500.0), picker.get_view(|event| event));
    window.click("Jan 31, 2026").expect("the box");
    let arrow = Icon::ChevronLeft.unicode().to_string();
    window.click(arrow.as_str()).expect("the arrow");
    assert!(window.find("January 2026").is_ok(), "it stays open");
    window.click("15").expect("the day");
    assert!(window.find("January 2026").is_err(), "it closes");
    let events: Vec<DateEvent> = window.into_messages().collect();
    assert_eq!(
        events,
        [
            DateEvent::MonthsMoved(-1),
            DateEvent::DateChosen(get_date(2026, 1, 15))
        ]
    );

    // Follow the Events and Stop at the Ends of the Calendar=======================================
    let get_title = |picker: &DatePicker, box_label: &str, title: &str| {
        let mut window = open((400.0, 500.0), picker.get_view(|event| event));
        window.click(box_label).expect("the box");
        window.find(title).is_ok()
    };
    picker.update(events[0]);
    assert!(get_title(&picker, "Jan 31, 2026", "December 2025"));
    picker.update(events[1]);
    assert_eq!(picker.get_date(), Some(get_date(2026, 1, 15)));
    assert!(get_title(&picker, "Jan 15, 2026", "January 2026"));
    picker.update(DateEvent::MonthsMoved(i32::MAX));
    assert!(get_title(&picker, "Jan 15, 2026", "December 9999"));
    picker.update(DateEvent::MonthsMoved(i32::MIN));
    assert!(get_title(&picker, "Jan 15, 2026", "January 1"));
}

#[test]
fn a_picker_closes_and_stays_in_the_window() {
    let picker = DatePicker::new(None, get_date(2026, 12, 30));
    let is_open = |window: &mut Simulator<'_, DateEvent>| window.find("December 2026").is_ok();
    let view = column![picker.get_view(|event| event), text("Elsewhere")].spacing(420);
    let mut window = open((400.0, 500.0), view.into());
    for way in ["box", "escape", "elsewhere"] {
        window.click("Choose a Date").expect("the box");
        assert!(is_open(&mut window), "{way}");
        match way {
            "box" => drop(window.click("Choose a Date")),
            "escape" => drop(window.tap_key(Named::Escape)),
            _ => drop(window.click("Elsewhere")),
        }
        assert!(!is_open(&mut window), "{way}");
    }

    // Open above the Box at the Bottom and Inside at the Right Edge================================
    let view = container(picker.get_view(|event| event))
        .align_right(Length::Fill)
        .align_bottom(Length::Fill);
    let mut window = open((400.0, 500.0), view.into());
    window.click("Choose a Date").expect("the box");
    let (today, trigger) = (
        find(&mut window, "Today"),
        find(&mut window, "Choose a Date"),
    );
    assert!(today.y + today.height < trigger.y);
    let last = find(&mut window, "Sa");
    assert!(last.x + last.width < 400.0 && find(&mut window, "December 2026").y > 0.0);
}

#[test]
fn colors_come_back_from_their_shades() {
    // Mix Each Color Again from the Hue the Picker Keeps===========================================
    let steps = (0..=255).step_by(15).map(|step| step as u8);
    for red in steps.clone() {
        for green in steps.clone() {
            for blue in steps.clone() {
                let color = [red, green, blue];
                let [low, high] = [color.iter().min(), color.iter().max()]
                    .map(|channel| f32::from(*channel.expect("a channel")));
                let saturation = if high > 0.0 { (high - low) / high } else { 0.0 };
                let mut picker = ColorPicker::new(color);
                picker.update(ColorEvent::ShadeMoved(saturation, high / 255.0));
                assert_eq!(picker.get_color(), color);
            }
        }
    }

    // Go around the Pure Hues======================================================================
    let mut picker = ColorPicker::new([255, 0, 0]);
    for (step, color) in [
        [255, 0, 0],
        [255, 255, 0],
        [0, 255, 0],
        [0, 255, 255],
        [0, 0, 255],
        [255, 0, 255],
        [255, 0, 0],
    ]
    .into_iter()
    .enumerate()
    {
        picker.update(ColorEvent::HueMoved(step as f32 / 6.0));
        assert_eq!(picker.get_color(), color);
    }

    // Keep the Hue While the Color Is Gray and Take Odd Numbers====================================
    picker.update(ColorEvent::HueMoved(4.0 / 6.0));
    picker.update(ColorEvent::ShadeMoved(0.0, 0.0));
    assert_eq!(picker.get_color(), [0, 0, 0]);
    picker.update(ColorEvent::ShadeMoved(1.0, 1.0));
    assert_eq!(picker.get_color(), [0, 0, 255]);
    picker.update(ColorEvent::ShadeMoved(f32::NAN, 1.0));
    assert_eq!(picker.get_color(), [255, 255, 255]);
    picker.update(ColorEvent::ShadeMoved(f32::NAN, f32::INFINITY));
    picker.update(ColorEvent::HueMoved(-7.0));
    assert_eq!(picker.get_color(), [0, 0, 0]);
}

#[test]
fn color_codes_are_read_or_refused() {
    let mut picker = ColorPicker::new([1, 2, 3]);
    let mut submit = |text: &str| {
        picker.update(ColorEvent::CodeChanged(text.to_owned()));
        picker.update(ColorEvent::CodeSubmitted);
        picker.get_color()
    };
    assert_eq!(submit("#2563EB"), [37, 99, 235]);
    assert_eq!(submit(" 25e "), [0x22, 0x55, 0xEE]);
    for text in ["", "#", "#12", "#GGGGGG", "+12345", "é1234", "#1234567890"] {
        assert_eq!(submit(text), [0x22, 0x55, 0xEE], "{text}");
    }
    let mut window = open((400.0, 400.0), picker.get_view(|event| event));
    assert!(window.find("#2255EE").is_ok(), "the last code is back");
}

#[test]
fn color_knob_follows_the_mouse_outside_its_field() {
    let picker = ColorPicker::new([37, 99, 235]);
    let mut window = open((400.0, 400.0), picker.get_view(|event| event));
    window.click("#2563EB").expect("the box");
    let label = find(&mut window, "#2563EB");

    // Press inside the Field and Go On Far to the Upper Right======================================
    let inside = Point::new(label.x + 60.0, label.center_y() + 110.0);
    let press = mouse::Event::ButtonPressed(mouse::Button::Left);
    let release = mouse::Event::ButtonReleased(mouse::Button::Left);
    let outside = Point::new(399.0, 1.0);
    point(&mut window, inside, press);
    let moved = mouse::Event::CursorMoved { position: outside };
    point(&mut window, outside, moved);
    point(&mut window, outside, release);
    point(&mut window, inside, moved);
    let events: Vec<ColorEvent> = window.into_messages().collect();
    assert!(matches!(
        events[0],
        ColorEvent::ShadeMoved(x, y) if x > 0.0 && x < 1.0 && y > 0.0 && y < 1.0
    ));
    assert_eq!(events.last(), Some(&ColorEvent::ShadeMoved(1.0, 1.0)));
}

#[test]
fn choices_send_their_value() {
    let items = [(1, "One"), (2, "Two")];
    let mut window = open(
        (300.0, 200.0),
        get_radio_group(&items, Some(1), |value| value),
    );
    let press = mouse::Event::ButtonPressed(mouse::Button::Left);
    let release = mouse::Event::ButtonReleased(mouse::Button::Left);
    point(&mut window, Point::new(40.0, 1.5 * FORM_ROW_HEIGHT), press);
    point(
        &mut window,
        Point::new(40.0, 1.5 * FORM_ROW_HEIGHT),
        release,
    );
    assert_eq!(window.into_messages().collect::<Vec<_>>(), [2]);
    for (on_toggled, count) in [(Some((|is_on| is_on) as fn(bool) -> bool), 1), (None, 0)] {
        let mut window = open((300.0, 200.0), get_switch("Animate", false, on_toggled));
        point(&mut window, Point::new(20.0, 0.5 * FORM_ROW_HEIGHT), press);
        let sent: Vec<bool> = window.into_messages().collect();
        assert!(sent.len() == count && sent.iter().all(|is_on| *is_on));
    }
}

#[test]
fn a_decimal_slider_ends_at_its_limits() {
    let get_row = |scale: SliderScale| {
        let field = FieldText {
            label: "Opacity:",
            hint: "Float",
            value: "0.5",
        };
        let row = get_decimal_slider_group(field, scale, Some, |_| None, None);
        get_form(vec![row.into()], 10.0)
    };
    let scale = SliderScale {
        lowest: -1.0,
        highest: 2.0,
        step: 0.1,
        value: 0.5,
    };

    // Drag the Slider beyond Both of Its Ends======================================================
    for (shift, end) in [(-500.0, -1.0), (900.0, 2.0)] {
        let mut window = open((600.0, 100.0), get_row(scale));
        let label = find(&mut window, "Opacity:");
        let start = Point::new(label.x + label.width + 60.0, label.center_y());
        point(
            &mut window,
            start,
            mouse::Event::ButtonPressed(mouse::Button::Left),
        );
        let position = Point::new(start.x + shift, start.y);
        point(
            &mut window,
            position,
            mouse::Event::CursorMoved { position },
        );
        let last = window.into_messages().last().flatten();
        assert!(last.is_some_and(|value: f64| (value - end).abs() < 1e-9));
    }

    // Draw a Scale Which Makes No Sense============================================================
    for (lowest, highest, step, value) in [
        (1.0, -1.0, 0.1, 0.0),
        (0.0, 1.0, 0.0, f64::NAN),
        (f64::NAN, f64::INFINITY, f64::NAN, 0.0),
    ] {
        let scale = SliderScale {
            lowest,
            highest,
            step,
            value,
        };
        let _ = open((600.0, 100.0), get_row(scale));
        let _ = open::<()>((300.0, 50.0), get_progress_bar(value));
    }
}

#[test]
fn search_finds_an_option() {
    let options = combo_box::State::new(vec!["Steel", "Titanium", "Bronze"]);
    let view = get_search_dropdown(&options, "Type to Search", None, |name| name);
    let mut window = open((300.0, 300.0), view.into());
    window.point_at(Point::new(60.0, 15.0));
    let _ = window.simulate(iced_test::simulator::click());
    window.typewrite("tit");
    let _ = window.tap_key(Named::Enter);
    assert_eq!(window.into_messages().collect::<Vec<_>>(), ["Titanium"]);
}

#[test]
fn a_list_closes_with_a_choice_or_without_one() {
    // Open the Two Kinds of Lists at a Known Place=================================================
    let makers: [fn() -> Element<'static, &'static str>; 2] = [
        || get_unit_dropdown(&METALS[..], Some("Bronze"), |name| name),
        || get_corner_menu(&METALS[..], "Bronze", |name| name),
    ];
    let left = mouse::Button::Left;
    let press = mouse::Event::ButtonPressed(left);
    for get_list in makers {
        let mut window = open((300.0, 300.0), get_list());
        assert!(window.find("Steel").is_err(), "it starts closed");

        // Close without a Message by Escape and Presses Elsewhere and When the Window Is Left======
        let leave = Event::Window(iced::window::Event::Unfocused);
        for way in 0..4 {
            point(&mut window, LIST_BOX, press);
            let box_edge = 33.4;
            assert!(find(&mut window, "Steel").y > box_edge, "it opens below");
            match way {
                0 => drop(window.tap_key(Named::Escape)),
                1 => point(&mut window, Point::new(280.0, 280.0), press),
                2 => point(&mut window, LIST_BOX, press),
                _ => drop(window.simulate([leave.clone()])),
            }
            assert!(window.find("Steel").is_err(), "way {way} closes it");
        }

        // Close with the Message of the Option=====================================================
        point(&mut window, LIST_BOX, press);
        let place = find(&mut window, "Titanium").center();
        point(&mut window, place, press);
        point(&mut window, place, mouse::Event::ButtonReleased(left));
        assert!(window.find("Steel").is_err(), "the choice closes it");
        assert_eq!(window.into_messages().collect::<Vec<_>>(), ["Titanium"]);
    }
}

#[test]
fn a_long_list_stays_in_a_low_window() {
    let names: Vec<String> = (0..40).map(|number| format!("Option {number}")).collect();
    let press = mouse::Event::ButtonPressed(mouse::Button::Left);
    for top in [0.0, 80.0, 160.0] {
        // Open the List below or above the Box on the Side with More Room==========================
        let list = get_unit_dropdown(&names[..], None, |name| name);
        let view = column![Space::new().height(top), list];
        let mut window = open((300.0, 200.0), view.into());
        point(&mut window, LIST_BOX + Vector::new(0.0, top), press);
        let first = find(&mut window, "Option 0");
        let is_above = top > 100.0;
        assert_eq!(first.y < top, is_above, "from {top}");
        assert!(first.y >= 0.0 && first.y + first.height <= 200.0);

        // Reach the Last Option with the Wheel=====================================================
        let delta = mouse::ScrollDelta::Pixels { x: 0.0, y: -5e3 };
        let wheel = mouse::Event::WheelScrolled { delta };
        point(&mut window, first.center(), wheel);
        let last = window.find("Option 39").expect("the last option");
        let last = last.visible_bounds().expect("the wheel shows it");
        assert!(last.y >= 0.0 && last.y + last.height <= 200.0);
        let release = mouse::Event::ButtonReleased(mouse::Button::Left);
        for event in [press, release] {
            point(&mut window, last.center(), event);
        }
        assert_eq!(window.into_messages().collect::<Vec<_>>(), ["Option 39"]);
    }
}

#[test]
fn the_chosen_option_is_readable() {
    let options = combo_box::State::new(METALS.to_vec());
    for theme in [ThemeOption::Light, ThemeOption::Dark] {
        for accent in [Accent::Blue, Accent::Purple] {
            let theme = theme.resolve_with(accent, Mode::None);
            let list = get_unit_dropdown(&METALS[..], Some("Steel"), |name| name);
            let search = get_search_dropdown(&options, "", Some(&"Steel"), |name| name);
            for view in [list, search.into()] {
                // Read the Row of the First Option from a Picture==================================
                let row = get_row_colors(view, &theme);
                let mut counts = HashMap::new();
                for color in &row {
                    *counts.entry(*color).or_insert(0) += 1;
                }
                let get_color = |[red, green, blue]: [u8; 3]| Color::from_rgb8(red, green, blue);
                let (fill, _) = counts
                    .iter()
                    .max_by_key(|(_, count)| **count)
                    .expect("a row");
                let fill = get_color(*fill);
                assert_ne!(fill, theme.palette().background, "the row is tinted");
                let best = row
                    .iter()
                    .map(|color| get_color(*color).relative_contrast(fill))
                    .fold(0.0, f32::max);
                assert!(best >= 4.5, "{theme} has {best}");
            }
        }
    }
}

#[test]
fn a_text_area_takes_several_lines() {
    let mut content = text_editor::Content::with_text("One");
    let actions = {
        let view = get_text_area(&content, "Notes", 90.0, |action| action);
        let mut window = open((300.0, 120.0), view.into());
        let press = mouse::Event::ButtonPressed(mouse::Button::Left);
        point(&mut window, Point::new(250.0, 20.0), press);
        let _ = window.tap_key(Named::Enter);
        window.typewrite("Two");
        window.into_messages().collect::<Vec<_>>()
    };
    actions
        .into_iter()
        .for_each(|action| content.perform(action));
    assert_eq!(content.text().trim_end(), "One\nTwo");
}
