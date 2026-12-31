//==================================================================================================
// Import
//==================================================================================================
// Import the Time an Operation Has Taken===========================================================
use std::time::Duration;

// Import Components from the Iced Library==========================================================
use iced::widget::{
    Column, Space, button, column, container, responsive, row, scrollable, stack, text,
};
use iced::{Alignment, Element, Length, Theme};

// Import the Icons and Their Font==================================================================
use crate::fonts::{self, get_text_width};
use lucide_icons::Icon;

// Import the Card over the Dimmed Window===========================================================
use crate::card::{CARD_PADDING, CARD_TITLE_GAP, CARD_TITLE_SIZE, get_card, get_modal_card};

// Import the Layer Which Decides What the Keys Do==================================================
use crate::key_layer::KeyLayer;

// Import the Progress Bar==========================================================================
use crate::progress::get_progress_bar;

// Import the Styles of the Buttons and the Texts===================================================
use crate::style::{
    get_accent_icon_style, get_primary_button_style, get_quiet_button_style, get_quiet_text_style,
    get_scrollbar_style, get_thin_scrollbar,
};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Font Size of a Dialog and the Narrowest Content=======================================
const DIALOG_TEXT_SIZE: f32 = 16.0;
// Define the Width of the Content of the Narrowest Dialog------------------------------------------
/// Width of the content of the narrowest dialog.
pub const DIALOG_MIN_WIDTH: f32 = 26.0 * DIALOG_TEXT_SIZE;

// Define the Gap between the Parts of a Message and of a Progress==================================
const MESSAGE_SPACING: f32 = 20.0;
const MESSAGE_MARGIN: f32 = 12.0;
const PROGRESS_SPACING: f32 = 16.0;

// Define the Smallest Width the Paddings and the Gap of the Buttons================================
const BUTTON_MIN_WIDTH: f32 = 7.0 * DIALOG_TEXT_SIZE;
const BUTTON_PADDING: f32 = 8.0;
const BUTTON_SIDE_PADDING: f32 = 14.0;
const BUTTON_GAP: f32 = 12.0;

// Define the Height of a Stage and the Gap between Two Lines=======================================
const STAGE_HEIGHT: f32 = 28.0;
const LINE_SPACING: f32 = 2.0;

// Define the Size of a Stage Icon and the Width of Its Column======================================
const ICON_SIZE: f32 = 18.0;
const ICON_WIDTH: f32 = 24.0;

// Define the Height of a Line of the Status========================================================
const STATUS_HEIGHT: f32 = 1.3 * DIALOG_TEXT_SIZE;

// Define the Height of a Line of the Text and of All around the Text of a Message==================
const TEXT_LINE: f32 = 1.3 * DIALOG_TEXT_SIZE;
const MESSAGE_FRAME: f32 = 2.0 * (MESSAGE_MARGIN + CARD_PADDING + CARD_TITLE_GAP + BUTTON_PADDING)
    + 1.3 * CARD_TITLE_SIZE
    + 1.0
    + MESSAGE_SPACING
    + TEXT_LINE;

// Define the Smallest Gap between a Text on the Left and One on the Right==========================
const MIN_GAP: f32 = DIALOG_TEXT_SIZE;

// Define the Longest Time the Width of a Dialog Allows For=========================================
const WIDEST_TIME: &str = "99:59";

//==================================================================================================
// Options
//==================================================================================================
// Declare How Far a Stage Has Come=================================================================
/// How far a stage has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageState {
    // Mark a Finished Stage with a Check Mark======================================================
    /// The stage is finished and shows a check mark.
    Done,

    // Mark the Running Stage Which Stands Out======================================================
    /// The stage is running and stands out.
    Active,

    // Mark a Stage on Hold Which Stands Out========================================================
    /// The stage is on hold and stands out.
    Paused,

    // Mark a Stage Not Begun in Gray===============================================================
    /// The stage has not begun and is gray.
    Waiting,
}

// Declare What Stands below the Progress Bar=======================================================
/// The text below the progress bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status<'a> {
    // Define the Latest Numbers or Names in Quiet Lines============================================
    /// The latest numbers or names, one per line, in gray.
    Details(Vec<String>),

    // Define the Word for a State the User Asked For===============================================
    /// A word for a state the user asked for, such as "Paused".
    Word(&'a str),
}

//==================================================================================================
// State
//==================================================================================================
// Declare the Style of a Text======================================================================
type TextStyle = fn(&Theme) -> text::Style;

// Declare a Button of a Dialog Dimmed without a Message============================================
/// A button of a dialog.
#[derive(Clone)]
pub struct Answer<'a, Message> {
    // Define the Text of the Button================================================================
    /// The text of the button.
    pub label: &'a str,

    // Define the Message of the Button=============================================================
    /// The message of the button, which is dimmed without one.
    pub on_press: Option<Message>,
}

// Declare the Buttons of a Dialog==================================================================
/// The buttons of a dialog.
#[derive(Clone)]
pub struct Answers<'a, Message> {
    // Define the Main Answer Solid on the Right====================================================
    /// The solid button on the right. Enter presses it in a message.
    pub accept: Answer<'a, Message>,

    // Define the Answer beside It Which Changes Nothing============================================
    /// The outlined button beside it. Escape presses it in a message.
    pub cancel: Option<Answer<'a, Message>>,

    // Define the Third Answer Alone on the Left====================================================
    /// A third button alone on the left.
    pub other: Option<Answer<'a, Message>>,
}

// Declare One Stage of an Operation================================================================
/// One stage of a long operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stage<'a> {
    // Define the State of the Stage================================================================
    /// How far the stage has come.
    pub state: StageState,

    // Define the Name of the Stage on the Left=====================================================
    /// The name of the stage on the left.
    pub label: &'a str,

    // Define the Text on the Right=================================================================
    /// The text on the right, such as a count.
    pub detail: String,
}

// Declare the Progress of an Operation=============================================================
/// The content of a progress dialog.
pub struct Progress<'a, Message> {
    // Define the Title and the Width of the Content================================================
    /// The title of the dialog.
    pub title: &'a str,

    // Define the Width of the Content==============================================================
    /// The width of the content. [`get_progress_width`] finds one that fits.
    pub width: f32,

    // Define the Stages from Top to Bottom=========================================================
    /// The stages from top to bottom.
    pub stages: Vec<Stage<'a>>,

    // Define the Finished Share from Zero to One and the Time Taken================================
    /// The finished share from 0 to 1.
    pub fraction: f64,

    // Define the Time after the Start==============================================================
    /// The time since the start, shown in minutes and seconds.
    pub elapsed: Duration,

    // Define the Status with the Number of Lines Kept Free for It==================================
    /// The text below the progress bar.
    pub status: Status<'a>,

    // Define the Number of Lines Kept Free for the Status==========================================
    /// The number of lines kept free for the status, so the dialog keeps its height.
    pub num_line: usize,

    // Define the Buttons Which Only a Click Presses================================================
    /// The buttons. Only a click presses them, so no key stops a long run by accident.
    pub answers: Option<Answers<'a, Message>>,
}

//==================================================================================================
// Function Name: get_dialog_layers
//   Description: Lay the dialogs over the window which keeps its place and gets no typing.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// Lays dialogs over the window.
///
/// The window keeps its scroll position, and only the last dialog gets the keyboard. The text
/// boxes confirm as in [`get_frame`](crate::page::get_frame). Call it also without a dialog, so the
/// window stays the same element.
pub fn get_dialog_layers<'a, Message: Clone + 'static>(
    window: Element<'a, Message>,
    dialogs: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    let num_dialog = dialogs.len();
    let window = KeyLayer::covered(window, num_dialog > 0);
    dialogs
        .into_iter()
        .enumerate()
        .fold(stack![window], |layers, (index, dialog)| {
            layers.push(KeyLayer::covered(dialog, index + 1 < num_dialog))
        })
        .into()
}

//==================================================================================================
// Function Name: get_message_dialog
//   Description: Generate a question or a report answered by a click or Enter or Escape.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// A question or a report with up to three buttons.
///
/// Enter presses the main button. Escape presses the cancel button, or the only button there is.
pub fn get_message_dialog<'a, Message: Clone + 'static>(
    title: &'a str,
    detail: String,
    answers: Answers<'a, Message>,
) -> Element<'a, Message> {
    // Let Escape Cancel or Close a Dialog with a Single Button=====================================
    let on_enter = answers.accept.on_press.clone();
    let on_escape = match (&answers.cancel, &answers.other) {
        (Some(cancel), _) => cancel.on_press.clone(),
        (None, None) => on_enter.clone(),
        (None, Some(_)) => None,
    };

    // Widen the Dialog When Its Buttons Need More Space============================================
    let width = DIALOG_MIN_WIDTH.max(get_answer_width(&answers));

    // Scroll a Text Too Long for the Window So the Buttons Stay in Sight===========================
    let dialog = responsive(move |window| {
        let detail = text(detail.clone())
            .size(DIALOG_TEXT_SIZE)
            .wrapping(text::Wrapping::WordOrGlyph);
        let detail = scrollable(container(detail).width(Length::Fill))
            .direction(get_thin_scrollbar())
            .style(get_scrollbar_style);
        let detail = container(detail).max_height((window.height - MESSAGE_FRAME).max(TEXT_LINE));
        let content = column![detail, get_answer_row(answers.clone())].spacing(MESSAGE_SPACING);
        get_dialog(title, width, content)
    });
    KeyLayer::answered(dialog.into(), on_enter, on_escape).into()
}

//==================================================================================================
// Function Name: get_progress_dialog
//   Description: Generate the stages of an operation with its progress and its buttons.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The stages of a long operation with a progress bar, a status and the time.
pub fn get_progress_dialog<'a, Message: Clone + 'a>(
    progress: Progress<'a, Message>,
) -> Element<'a, Message> {
    // Define One Row per Stage=====================================================================
    let stages = Column::with_children(progress.stages.into_iter().map(get_stage_row));

    // Define the Bar with Its Percentage===========================================================
    let bar = get_progress_bar(progress.fraction);

    // Define the Status beside the Time in Minutes and Seconds=====================================
    let seconds = progress.elapsed.as_secs();
    let time = format!("{}:{:02}", seconds / 60, seconds % 60);
    let status = row![
        get_status_lines(progress.status, progress.num_line),
        text(time).size(DIALOG_TEXT_SIZE),
    ]
    .spacing(MIN_GAP);

    // Return the Dialog with Its Buttons at the Bottom=============================================
    let width = progress.answers.as_ref().map_or(progress.width, |answers| {
        progress.width.max(get_answer_width(answers))
    });
    let content = column![stages.spacing(LINE_SPACING), bar, status]
        .push(progress.answers.map(get_answer_row))
        .spacing(PROGRESS_SPACING);
    get_dialog(progress.title, width, content)
}

//==================================================================================================
// Function Name: get_progress_width
//   Description: Calculate the width which holds the longest stages and lines of the status.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The width that holds the longest stages and lines a progress dialog will show.
///
/// Pass the longest texts once, so the dialog keeps its width while its numbers change.
pub fn get_progress_width(stages: &[Stage<'_>], lines: &[String]) -> f32 {
    // Measure Each Stage in Bold as It Looks While It Is Active====================================
    let stages = stages.iter().map(|stage| {
        ICON_WIDTH
            + get_text_width(stage.label, DIALOG_TEXT_SIZE, fonts::BOLD)
            + MIN_GAP
            + get_text_width(&stage.detail, DIALOG_TEXT_SIZE, fonts::REGULAR)
    });

    // Measure Each Line beside the Time============================================================
    let time = MIN_GAP + get_text_width(WIDEST_TIME, DIALOG_TEXT_SIZE, fonts::REGULAR);
    let lines = lines
        .iter()
        .map(|line| get_text_width(line, DIALOG_TEXT_SIZE, fonts::REGULAR) + time);

    // Return the Widest of Them in Whole Pixels====================================================
    stages.chain(lines).fold(DIALOG_MIN_WIDTH, f32::max).ceil()
}

//==================================================================================================
// Function Name: get_dialog
//   Description: Place a content of a fixed width on a titled card over the dimmed window.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_dialog<'a, Message: 'a>(
    title: &'a str,
    width: f32,
    content: Column<'a, Message>,
) -> Element<'a, Message> {
    let card = get_card(title, content.width(width).into());
    get_modal_card(card.width(width + 2.0 * CARD_PADDING))
}

//==================================================================================================
// Function Name: get_button_width
//   Description: Get the width of a button which grows with a long label.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_button_width(label: &str) -> f32 {
    let width = get_text_width(label, DIALOG_TEXT_SIZE, fonts::REGULAR) + 2.0 * BUTTON_SIDE_PADDING;
    width.ceil().max(BUTTON_MIN_WIDTH)
}

//==================================================================================================
// Function Name: get_answer_width
//   Description: Get the width the buttons of a dialog take side by side.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_answer_width<Message>(answers: &Answers<'_, Message>) -> f32 {
    [&answers.other, &answers.cancel]
        .into_iter()
        .flatten()
        .map(|answer| get_button_width(answer.label) + BUTTON_GAP)
        .sum::<f32>()
        + get_button_width(answers.accept.label)
}

//==================================================================================================
// Function Name: get_answer_row
//   Description: Generate the row of buttons with the main one on the right.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_answer_row<'a, Message: Clone + 'a>(answers: Answers<'a, Message>) -> Element<'a, Message> {
    row![]
        .push(answers.other.map(|answer| get_answer_button(answer, false)))
        .push(Space::new().width(Length::Fill))
        .push(
            answers
                .cancel
                .map(|answer| get_answer_button(answer, false)),
        )
        .push(get_answer_button(answers.accept, true))
        .spacing(BUTTON_GAP)
        .into()
}

//==================================================================================================
// Function Name: get_answer_button
//   Description: Generate a button of a dialog solid when it is the main one.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_answer_button<'a, Message: Clone + 'a>(
    answer: Answer<'a, Message>,
    is_main: bool,
) -> Element<'a, Message> {
    button(text(answer.label).size(DIALOG_TEXT_SIZE).center())
        .padding(BUTTON_PADDING)
        .width(get_button_width(answer.label))
        .style(if is_main {
            get_primary_button_style
        } else {
            get_quiet_button_style
        })
        .on_press_maybe(answer.on_press)
        .into()
}

//==================================================================================================
// Function Name: get_stage_row
//   Description: Generate a stage with its icon and its detail standing out while it is active.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_stage_row<'a, Message: 'a>(stage: Stage<'a>) -> Element<'a, Message> {
    // Define the Icon the Font and the Colors of the Icon and of the Label=========================
    let (icon, font, icon_style, label_style): (_, _, TextStyle, TextStyle) = match stage.state {
        StageState::Done => (Icon::Check, fonts::REGULAR, text::default, text::default),
        StageState::Active => (
            Icon::ChevronRight,
            fonts::BOLD,
            get_accent_icon_style,
            text::default,
        ),
        StageState::Paused => (
            Icon::Pause,
            fonts::BOLD,
            get_accent_icon_style,
            text::default,
        ),
        StageState::Waiting => (
            Icon::Circle,
            fonts::REGULAR,
            get_quiet_text_style,
            get_quiet_text_style,
        ),
    };

    // Return the Row with the Detail on the Right==================================================
    let icon = text(icon.unicode())
        .font(fonts::ICON)
        .size(ICON_SIZE)
        .style(icon_style);
    row![
        container(icon).width(ICON_WIDTH),
        text(stage.label)
            .size(DIALOG_TEXT_SIZE)
            .font(font)
            .style(label_style),
        Space::new().width(Length::Fill),
        text(stage.detail)
            .size(DIALOG_TEXT_SIZE)
            .style(get_quiet_text_style),
    ]
    .height(STAGE_HEIGHT)
    .align_y(Alignment::Center)
    .into()
}

//==================================================================================================
// Function Name: get_status_lines
//   Description: Generate the lines of the status and keep the place of the empty ones.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_status_lines<'a, Message: 'a>(status: Status<'a>, num_line: usize) -> Element<'a, Message> {
    let mut lines: Vec<Element<'a, Message>> = match status {
        Status::Details(details) => details
            .into_iter()
            .map(|detail| {
                text(detail)
                    .size(DIALOG_TEXT_SIZE)
                    .style(get_quiet_text_style)
                    .into()
            })
            .collect(),
        Status::Word(word) => vec![text(word).size(DIALOG_TEXT_SIZE).into()],
    };
    lines.resize_with(num_line.max(lines.len()), || Space::new().into());
    Column::with_children(
        lines
            .into_iter()
            .map(|line| container(line).height(STATUS_HEIGHT).into()),
    )
    .spacing(LINE_SPACING)
    .width(Length::Fill)
    .into()
}
