//==================================================================================================
// Import
//==================================================================================================
// Import the Gallery and the Widgets under Test====================================================
use gudget::Icon;
use gudget::button::get_quiet_button;
use gudget::card::{get_card, get_card_with_actions, get_form_column};
use gudget::fonts;
use gudget::form::{
    FORM_ROW_SPACING, FieldText, FormRow, get_control_row, get_form, get_integer_group,
    get_read_only_group, get_text_area,
};
use gudget::help::get_info_icon;
use gudget::page::get_page_row;
use gudget::sizes::{FORM_MIN_WIDTH, MIN_WINDOW_SIZE, PAGE_MIN_GAP};
use gudget_gallery::examples::{Examples, Kind};
use gudget_gallery::program::{Message as ProgramMessage, Page};
use gudget_gallery::{Gallery, Message, Part};

// Import Components from the Iced Library==========================================================
use iced::widget::{Space, column, container, text, text_editor};
use iced::{Element, Length, Rectangle, Settings, Size};

// Import the Window without a Screen===============================================================
use iced_test::Simulator;
use iced_test::core::renderer::Headless;
use iced_test::futures::futures::executor::block_on;
use iced_test::runtime::{UserInterface, user_interface::Cache};

// Import a Clock===================================================================================
use std::time::Instant;

//==================================================================================================
// Constants
//==================================================================================================
// Define a Large Window in Which Nothing Is Short of Room==========================================
const LARGE: Size = Size::new(1512.0, 821.0);

//==================================================================================================
// Helper Functions
//==================================================================================================
//==================================================================================================
// Function Name: open
//   Description: Open a view of a given size in a window without a screen.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn open<M>(size: Size, view: Element<'_, M>) -> Simulator<'_, M> {
    let settings = Settings {
        default_font: fonts::REGULAR,
        fonts: fonts::BYTES.map(Into::into).to_vec(),
        ..Settings::default()
    };
    Simulator::with_size(settings, size, view)
}

//==================================================================================================
// Function Name: find
//   Description: Get the place of a text in a window.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn find<M>(window: &mut Simulator<'_, M>, label: &str) -> Rectangle {
    window.find(label).expect(label).bounds()
}

//==================================================================================================
// Function Name: get_rows
//   Description: Get a form with a stepper and an information icon.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_rows<'a>() -> Element<'a, ()> {
    let field = FieldText {
        label: "Number of Teeth on It:",
        hint: "Integer",
        value: "18",
    };
    let row = get_integer_group(field, (), (), |_| (), ());
    let row = row.with_info(get_info_icon("The teeth.", Vec::new()));
    get_form(vec![row.into()], FORM_ROW_SPACING)
}

//==================================================================================================
// Function Name: get_short
//   Description: Get a form with one short row.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_short<'a>() -> Element<'a, ()> {
    get_form(vec![get_read_only_group("A:", "1").into()], 0.0)
}

//==================================================================================================
// Function Name: get_form_width
//   Description: Get the width of the form beside a plot which takes all it gets.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_form_width(width: f32, card: Element<'_, ()>) -> f32 {
    let plot = container(text("Plot")).center(Length::Fill).into();
    let page = get_page_row(get_form_column(vec![card]), plot);
    let mut window = open(Size::new(width, 700.0), page);
    let plot = find(&mut window, "Plot").center_x();
    2.0 * plot - width - PAGE_MIN_GAP
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn a_form_gives_up_its_margins_for_the_plot() {
    // Keep the Usual Width While the Plot Has Enough Room==========================================
    let get_width = |width| get_form_width(width, get_card("Gear", get_rows()).into());
    assert!((get_width(1025.0) - FORM_MIN_WIDTH).abs() < 1.0);

    // Give the Plot Its Width First and Stop Where the Controls Just Fit===========================
    assert!((get_width(1000.0) - 535.0).abs() < 1.0);
    let least = get_width(800.0);
    assert!((450.0..520.0).contains(&least), "{least}");
    assert!((get_width(860.0) - least).abs() < 1.0);
    let cards = column![get_card("Gear", get_rows()), get_card("Note", get_short())];
    assert!((get_form_width(800.0, cards.into()) - least).abs() < 1.0);

    // Count a Text Area by Its Smallest Width However Long Its Text Is=============================
    let notes = text_editor::Content::with_text(&"A long line of notes ".repeat(50));
    let area = get_text_area(&notes, "Notes", 90.0, |_| ());
    let card = get_card("Gear", column![get_rows(), area].into());
    assert!((get_form_width(800.0, card.into()) - least).abs() < 1.0);

    // Compare the Controls in Both Widths==========================================================
    let mut wide = open(LARGE, get_card("Gear", get_rows()).into());
    let mut tight = open(
        Size::new(least, 400.0),
        get_form_column(vec![get_card("Gear", get_rows()).into()]),
    );
    for label in [
        "Number of Teeth on It:",
        &Icon::Plus.unicode().to_string(),
        &Icon::Info.unicode().to_string(),
    ] {
        let (wide, tight) = (find(&mut wide, label), find(&mut tight, label));
        assert!((wide.width - tight.width).abs() < 0.5, "{label}");
    }
    let get_length = |window: &mut Simulator<'_, ()>| {
        let info = Icon::Info.unicode().to_string();
        find(window, &info).x - find(window, "Number of Teeth on It:").x
    };
    let (wide, tight) = (get_length(&mut wide), get_length(&mut tight));
    assert!((wide - tight).abs() < 1.5, "{wide} {tight}");

    // Keep Both Corners of a Header Free of a Long Title===========================================
    let title = "Loads on Every Tooth of the Gear";
    let clear = || get_quiet_button("Clear Every Row", Some(())).into();
    let get_header = || {
        let rows = Space::new().height(40.0).into();
        get_card_with_actions(title, Space::new().into(), clear(), rows)
    };
    let mut wide = open(LARGE, get_header().into());
    let needed = find(&mut wide, title).width + 2.0 * find(&mut wide, "Clear Every Row").width;
    let width = get_form_width(800.0, get_header().into());
    assert!(width > needed.min(FORM_MIN_WIDTH - 1.0), "{width} {needed}");
}

#[test]
fn a_long_text_wraps_only_once() {
    let _ = open::<()>(LARGE, text("").into());
    let mut renderer = block_on(<iced::Renderer as Headless>::new(
        fonts::REGULAR,
        16.into(),
        Some("tiny-skia"),
    ))
    .expect("the renderer");
    for width in [420.0, 960.0] {
        let notes = text_editor::Content::with_text(&"A long line of notes \n".repeat(3000));
        // Build Six Frames of the Same Page========================================================
        let mut cache = Cache::new();
        let times = [(); 6].map(|()| {
            let area = get_text_area(&notes, "Notes", 90.0, |_| ());
            let form = if width < FORM_MIN_WIDTH {
                get_form(vec![FormRow::new("Notes", area).into()], FORM_ROW_SPACING)
            } else {
                column![get_rows(), area].into()
            };
            let form = get_card("Gear", form);
            let plot = Space::new().width(Length::Fill).height(Length::Fill);
            let page = if width < FORM_MIN_WIDTH {
                form.into()
            } else {
                get_page_row(form.into(), plot.into())
            };
            let start = Instant::now();
            let size = Size::new(width, 400.0);
            let window = UserInterface::<(), _, _>::build(
                page,
                size,
                std::mem::take(&mut cache),
                &mut renderer,
            );
            let time = start.elapsed().as_secs_f64();
            cache = window.into_cache();
            time
        });

        // Take the Fastest Later Frame as Tests beside This One Slow Some Down=====================
        let fastest = times[1..].iter().copied().fold(f64::INFINITY, f64::min);
        assert!(fastest < 0.01 * times[0], "{width}: {times:?}");
    }
}

#[test]
fn a_narrow_row_shortens_its_first_control() {
    // Keep the Stepper and the Icon Whole==========================================================
    let plus = Icon::Plus.unicode().to_string();
    let info = Icon::Info.unicode().to_string();
    for width in [320.0, 360.0, 900.0] {
        let mut window = open(Size::new(width, 100.0), get_rows());
        let mut wide = open(LARGE, get_rows());
        for label in [&plus, &info] {
            let (tight, wide) = (find(&mut window, label), find(&mut wide, label));
            assert!((tight.width - wide.width).abs() < 0.5, "{width}");
            assert!(tight.x + tight.width <= width + 0.5, "{width}");
        }
    }

    // Give a Control Which Fills the Row What the Other One Leaves=================================
    let filling = |label| container(text(label)).center_x(Length::Fill).into();
    for (cells, center) in [
        ([filling("Filling"), Space::new().width(88.0).into()], 150.0),
        ([Space::new().width(88.0).into(), filling("Filling")], 250.0),
    ] {
        let row: Element<'_, ()> = get_control_row(cells);
        let mut window = open(Size::new(400.0, 40.0), row);
        let place = find(&mut window, "Filling");
        assert!((place.center_x() - center).abs() < 1.0, "{place:?}");
        assert!((place.center_y() - 20.0).abs() < 1.0, "{place:?}");
    }
}

#[test]
fn buttons_without_room_move_to_the_next_line() {
    let examples = Examples::default();
    let mut window = open(Size::new(230.0, 200.0), examples.view(Kind::Button));
    let mut wide = open(LARGE, examples.view(Kind::Button));
    let first = find(&mut window, "Add");
    let last = find(&mut window, "Grid");
    assert!(last.y > first.y + first.height, "{first:?} {last:?}");
    assert!((last.width - find(&mut wide, "Grid").width).abs() < 0.5);
}

#[test]
fn the_smallest_window_keeps_every_control_whole() {
    // Compare the Texts on the Cards with the Ones in a Large Window===============================
    let mut gallery = Gallery::default();
    let compare = |gallery: &Gallery, labels: &[&str]| {
        let mut small = open(MIN_WINDOW_SIZE, gallery.view());
        let mut large = open(LARGE, gallery.view());
        for label in labels {
            let (small, large) = (find(&mut small, label), find(&mut large, label));
            assert!((small.width - large.width).abs() < 0.5, "{label}");
            assert!(small.x + small.width < MIN_WINDOW_SIZE.width, "{label}");
        }
    };
    let plus = Icon::Plus.unicode().to_string();
    compare(
        &gallery,
        &[
            "Waiting",
            "Clear",
            "Grid",
            "Wave Length:",
            "Opacity:",
            &plus,
        ],
    );

    // Move the Third Column of Cards under the Other Two===========================================
    let get_top = |size: Size, title| find(&mut open(size, gallery.view()), title).y;
    let title = "Checkbox, Radio and Switches";
    assert!(get_top(LARGE, title) < get_top(LARGE, "Text Input"));
    assert!(get_top(MIN_WINDOW_SIZE, title) > get_top(MIN_WINDOW_SIZE, "Text Input"));

    let [dropdown, input] = ["Dropdown List", "Text Input"].map(|t| get_top(MIN_WINDOW_SIZE, t));
    assert!(dropdown < input);

    // Keep the Widest Card Whole in a Window of Any Width==========================================
    let trash = Icon::Trash2.unicode().to_string();
    let get_width = |width: f32| {
        let size = Size::new(width, LARGE.height);
        find(&mut open(size, gallery.view()), &trash).width
    };
    let whole = get_width(LARGE.width);
    for step in 0..=14 {
        let width = 940.0 + 40.0 * step as f32;
        assert!((get_width(width) - whole).abs() < 0.1, "{width}");
    }

    // Leave the Controls of the 3D View Free of the Note and the Legend============================
    let _ = gallery.update(Message::PartSelected(Part::Program));
    for page in [Page::Geometry, Page::Loads] {
        let message = ProgramMessage::PageSelected(page);
        let _ = gallery.update(Message::ProgramChanged(message));
        compare(&gallery, &["Axes", "Picked Face"]);
        let mut small = open(MIN_WINDOW_SIZE, gallery.view());
        let axes = find(&mut small, "Axes");
        let legend = find(&mut small, "Picked Face");
        assert!(axes.x + axes.width < legend.x, "{axes:?} {legend:?}");
        assert!(
            small.find("Steel\nOne Piece").is_err(),
            "the note is hidden"
        );
        let mut large = open(LARGE, gallery.view());
        assert!(large.find("Steel\nOne Piece").is_ok(), "the note is shown");
        let mut tiny = open(Size::new(840.0, 600.0), gallery.view());
        assert!(tiny.find("Picked Face").is_err(), "the legend is hidden");
    }
}
