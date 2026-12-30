//==================================================================================================
// Import
//==================================================================================================
// Import the Gallery===============================================================================
use gudget::fonts;
use gudget::theme::ThemeOption;
use gudget_gallery::code::{get_clean_source, get_tokens};
use gudget_gallery::examples::{self, Group, Kind, dialog, tiles};
use gudget_gallery::program::{self, Program, Rim};
use gudget_gallery::{Gallery, Message, Part};

// Import Components from the Iced Library==========================================================
use iced::{Element, Settings, Size};

// Import the Shared Pointer to a Mesh==============================================================
use std::sync::Arc;

// Import the Window without a Screen===============================================================
use iced_test::Simulator;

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
// Function Name: show
//   Description: Open an example of the gallery.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn show(gallery: &mut Gallery, kind: Kind) {
    let _ = gallery.update(Message::GroupSelected(kind.get_group()));
    let _ = gallery.update(Message::KindSelected(kind));
}

//==================================================================================================
// Function Name: click
//   Description: Click a text of the gallery and hand the messages back to it.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn click(gallery: &mut Gallery, label: &str) {
    let mut window = open((1512.0, 1400.0), gallery.view());
    window.click(label).expect(label);
    let messages: Vec<Message> = window.into_messages().collect();
    assert!(!messages.is_empty(), "{label} sends nothing");
    for message in messages {
        let _ = gallery.update(message);
    }
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn every_example_stands_beside_its_code() {
    let mut gallery = Gallery::default();
    for kind in Kind::ALL {
        show(&mut gallery, *kind);
        let mut window = open((1512.0, 821.0), gallery.view());
        assert!(window.find(kind.get_label()).is_ok(), "{kind:?} has a tab");
        let is_plot = matches!(kind.get_group(), Group::Plots | Group::Models);
        assert!(is_plot || window.find(kind.get_title()).is_ok());

        // Compare the Colored Code with Its File and Copy It=======================================
        let (shown, _, spans) = gallery.code.as_ref().expect("the code");
        let code: String = spans.iter().map(|span| span.text.as_ref()).collect();
        assert!(shown == kind && code == get_clean_source(kind.get_source()));
        window.click("Copy").expect("the button");
        assert!(matches!(
            window.into_messages().collect::<Vec<_>>()[..],
            [Message::CodeCopied]
        ));
    }
}

#[test]
fn code_loses_only_its_padding() {
    for kind in Kind::ALL {
        let (source, code) = (kind.get_source(), get_clean_source(kind.get_source()));
        let get_code_lines = |text: &str| -> Vec<String> {
            text.lines()
                .filter(|line| !line.is_empty() && !line.trim_start().starts_with("//"))
                .map(String::from)
                .collect()
        };
        assert_eq!(get_code_lines(source), get_code_lines(&code));
        assert!(!code.contains("===") && !code.contains("---"));
        assert!(!code.contains("Function Name") && !code.contains("\n\n\n"));

        // Color Every Letter Once==================================================================
        let joined: String = get_tokens(&code)
            .into_iter()
            .map(|(_, text)| text)
            .collect();
        assert_eq!(joined, code);
    }

    // Read a Quotation Mark inside a Text and a Text Which Never Ends==============================
    for odd in ["\"a\\\"b\" x", "\"é", "1_0.5 é // end", ""] {
        let joined: String = get_tokens(odd).into_iter().map(|(_, text)| text).collect();
        assert_eq!(joined, odd);
    }
    assert_eq!(get_tokens("\"a\\\"b\" x").len(), 2);
}

#[test]
fn one_theme_rules_the_whole_window() {
    let mut gallery = Gallery::default();
    let choose = |theme| {
        Message::ExampleChanged(examples::Message::Tiles(tiles::Message::ThemeSelected(
            theme,
        )))
    };
    let _ = gallery.update(choose(ThemeOption::Dark));
    assert_eq!(gallery.program.theme, ThemeOption::Dark);
    let message = program::Message::ThemeSelected(ThemeOption::Light);
    let _ = gallery.update(Message::ProgramChanged(message));
    assert_eq!(gallery.examples.tiles.theme, ThemeOption::Light);
    assert_eq!(
        gallery.theme(),
        ThemeOption::Light.resolve(iced::theme::Mode::Dark)
    );
}

#[test]
fn examples_answer_to_a_click() {
    let mut gallery = Gallery::default();
    show(&mut gallery, Kind::Button);
    click(&mut gallery, "Add");
    click(&mut gallery, "Add");
    assert_eq!(gallery.examples.button.count, 2);
    click(&mut gallery, "Clear");
    assert_eq!(gallery.examples.button.count, 0);
    show(&mut gallery, Kind::Progress);
    for _ in 0..7 {
        click(&mut gallery, "Next");
    }
    let mut window = open((1512.0, 821.0), gallery.view());
    assert!(window.find("Wave 20 of 20").is_ok());
    window.click("Next").expect("the button");
    assert_eq!(
        window.into_messages().count(),
        0,
        "the last wave is the end"
    );

    // Cover the Bars with the Dialog of Its Example Alone==========================================
    show(&mut gallery, Kind::Dialog);
    click(&mut gallery, "Ask…");
    let mut window = open((1512.0, 821.0), gallery.view());
    window.click("Plots").expect("the bar");
    assert_eq!(window.into_messages().count(), 0);
    click(&mut gallery, "Cancel");
    let is_answered = matches!(
        &gallery.examples.dialog,
        dialog::Example {
            is_asking: false,
            answer: "Cancel",
            ..
        }
    );
    assert!(is_answered);
    click(&mut gallery, "Plots");
    assert_eq!(gallery.part, Part::Plots);
}

#[test]
fn the_program_draws_the_gear_of_its_form() {
    let mut program = Program::default();
    program.draw();
    let get_gear = |program: &Program| Arc::clone(&program.gear.as_ref().expect("the gear").1);
    let first = get_gear(&program);

    // Keep the Mesh While Only the View Changes====================================================
    program.update(program::Message::AxesPressed);
    program.update(program::Message::FitPressed);
    assert!(Arc::ptr_eq(&first, &get_gear(&program)));

    // Make It Again for Another Tooth and without Any==============================================
    program.update(program::Message::TeethStepped(true));
    let second = get_gear(&program);
    assert_eq!(
        second.triangles.len() * 18,
        first.triangles.len() * 19,
        "one tooth more"
    );
    program.update(program::Message::RimSelected(Rim::Smooth));
    assert!(get_gear(&program).edges.len() < second.edges.len());

    // Keep the Teeth outside the Bore at the Largest Depth=========================================
    program.update(program::Message::RimSelected(Rim::Teeth));
    program.update(program::Message::DepthChanged(String::from("1")));
    program.update(program::Message::DepthSubmitted);
    let lowest = get_gear(&program)
        .positions
        .iter()
        .map(|[x, y, _]| x.hypot(*y))
        .fold(f32::MAX, f32::min);
    assert!((lowest - 0.018).abs() < 1e-6);
}
