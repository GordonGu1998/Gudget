//==================================================================================================
// Import
//==================================================================================================
// Import the Example and the Widgets under Test====================================================
use gudget::button::get_primary_button;
use gudget::entry::{
    validate_float_range, validate_fraction, validate_integer_input, validate_non_negative_float,
    validate_positive_float,
};
use gudget::menu::{Menu, MenuItem, get_menu_bar};
use gudget::page::get_page_row;
use gudget::sizes::{FORM_MIN_WIDTH, PAGE_MIN_GAP};
use gudget::theme::{ThemeOption, get_window_color};
use gudget::{fonts, style};
use gudget_gallery::{Domain, Gallery, Message, Page, Part};

// Import Components from the Iced Library==========================================================
use iced::widget::{button, column, container, text};
use iced::{Element, Event, Length, Point, Settings, Size, keyboard, mouse, theme::Mode, window};

// Import the Window without a Screen===============================================================
use iced_test::Simulator;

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
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
fn click(gallery: &mut Gallery, label: &str) {
    let mut window = open(Size::new(1512.0, 821.0), gallery.view());
    window.click(label).expect(label);
    let messages: Vec<Message> = window.into_messages().collect();
    assert_eq!(messages.len(), 1, "{label} sends one message");
    for message in messages {
        gallery.update(message);
    }
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn every_bar_opens_its_page() {
    let mut gallery = Gallery::default();
    click(&mut gallery, "Loads");
    assert_eq!(gallery.page, Page::Loads);
    click(&mut gallery, "Solver");
    assert_eq!(gallery.domain, Domain::Solver);
    click(&mut gallery, "Settings");
    assert_eq!(gallery.part, Part::Settings);
    click(&mut gallery, "Dark");
    assert_eq!(gallery.theme, ThemeOption::Dark);
}

#[test]
fn table_adds_and_switches_answer() {
    let mut gallery = Gallery {
        page: Page::Loads,
        ..Gallery::default()
    };
    click(&mut gallery, "Add");
    assert_eq!(gallery.loads.len(), 3);
    click(&mut gallery, "2");
    assert_eq!(gallery.selected, Some(1));
    click(&mut gallery, "3D");
    assert!(gallery.is_3d);
}

#[test]
fn dialog_covers_the_window() {
    let mut gallery = Gallery {
        domain: Domain::Controls,
        ..Gallery::default()
    };
    click(&mut gallery, "Dialog…");
    assert!(gallery.is_asking);

    // Click a Bar behind the Veil==================================================================
    let mut window = open(Size::new(1512.0, 821.0), gallery.view());
    window.click("Settings").expect("the bar");
    assert_eq!(window.into_messages().count(), 0);

    // Close the Dialog and Reach the Bar Again=====================================================
    click(&mut gallery, "Continue");
    assert!(!gallery.is_asking);
    click(&mut gallery, "Settings");
    assert_eq!(gallery.part, Part::Settings);
}

#[test]
fn menu_sends_the_choice_and_closes() {
    // Choose an Item and Find the Menu Closed======================================================
    let gallery = Gallery::default();
    let mut window = open(Size::new(1512.0, 821.0), gallery.view());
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
    let mut window = open(Size::new(1512.0, 821.0), gallery.view());
    window.click("File").expect("the title");
    window.click("Export Results…").expect("the item");
    assert!(window.find("Export Results…").is_ok());
    assert_eq!(window.into_messages().count(), 0);
}

#[test]
fn menu_closes_like_a_native_one() {
    let gallery = Gallery::default();
    let mut window = open(Size::new(1512.0, 821.0), gallery.view());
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
    window.click("Solver").expect("the tab");
    assert!(window.find("Light Theme").is_err());
    let messages: Vec<Message> = window.into_messages().collect();
    assert!(matches!(
        messages[..],
        [Message::DomainSelected(Domain::Solver)]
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
    let gallery = Gallery::default();
    let mut window = open(Size::new(280.0, 400.0), gallery.view());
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
        validate_positive_float("50.000", stored, to_si, to_unit).0,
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
