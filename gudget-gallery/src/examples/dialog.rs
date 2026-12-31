//==================================================================================================
// Import
//==================================================================================================
// Import the Time an Operation Has Taken===========================================================
use std::time::Duration;

// Import Components from the Iced Library==========================================================
use iced::widget::{column, row, text};
use iced::{Alignment, Element};

// Import the Buttons and the Dialogs===============================================================
use gudget::button::{get_primary_button, get_quiet_button};
use gudget::dialog::{
    Answer, Answers, Progress, Stage, StageState, Status, get_message_dialog, get_progress_dialog,
    get_progress_width,
};
use gudget::form::{FORM_GAP, FORM_TEXT_SIZE};

//==================================================================================================
// State
//==================================================================================================
#[derive(Default)]
pub struct Example {
    // Define Whether the Question Is Open==========================================================
    pub is_asking: bool,

    // Tell Whether the Operation in Work Is Paused=================================================
    pub work: Option<bool>,

    // Define the Last Answer=======================================================================
    pub answer: &'static str,
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Open Question=====================================================
    Asked,

    // Define the Message for the Answer============================================================
    Answered(&'static str),

    // Define the Message for the Start of the Work=================================================
    Started,

    // Define the Message for the Pause of the Work=================================================
    Paused(bool),

    // Define the Message for the End of the Work===================================================
    Cancelled,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Asked => self.is_asking = true,
            Message::Answered(answer) => (self.is_asking, self.answer) = (false, answer),
            Message::Started => self.work = Some(false),
            Message::Paused(is_paused) => self.work = Some(is_paused),
            Message::Cancelled => self.work = None,
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let buttons = row![
            get_primary_button("Ask…", Some(Message::Asked)),
            get_quiet_button("Run…", Some(Message::Started)),
        ]
        .spacing(FORM_GAP);
        let answer = if self.answer.is_empty() {
            String::from("No answer yet")
        } else {
            format!("Answer: {}", self.answer)
        };
        column![buttons, text(answer).size(FORM_TEXT_SIZE)]
            .spacing(FORM_GAP)
            .align_x(Alignment::Center)
            .into()
    }

    // Hand the Open Dialog to the Program Which Lays It over Its Window============================
    pub fn get_dialog(&self) -> Option<Element<'_, Message>> {
        if let Some(is_paused) = self.work {
            return Some(get_work_dialog(is_paused));
        }
        self.is_asking.then(|| {
            let answer = |label| Answer {
                label,
                on_press: Some(Message::Answered(label)),
            };
            get_message_dialog(
                "Save the Changes?",
                String::from("The gear has changed since it was last saved."),
                Answers {
                    accept: answer("Save"),
                    cancel: Some(answer("Cancel")),
                    other: Some(answer("Don’t Save")),
                },
            )
        })
    }
}

//==================================================================================================
// Function Name: get_work_dialog
//   Description: Show an operation in its second stage which goes on until it is cancelled.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_work_dialog<'a>(is_paused: bool) -> Element<'a, Message> {
    let now = if is_paused {
        StageState::Paused
    } else {
        StageState::Active
    };
    let stages = [
        (StageState::Done, "Mesh", ""),
        (now, "Colors", "Step 4 of 9"),
        (StageState::Waiting, "Picture", ""),
    ];
    let stages: Vec<Stage<'_>> = stages
        .map(|(state, label, detail)| Stage {
            state,
            label,
            detail: String::from(detail),
        })
        .into();
    let lines = vec![String::from("120 of 260 triangles")];
    let width = get_progress_width(&stages, &lines);
    let (label, status) = if is_paused {
        ("Resume", Status::Word("Paused"))
    } else {
        ("Pause", Status::Details(lines))
    };
    get_progress_dialog(Progress {
        title: "Drawing the Gear",
        width,
        stages,
        fraction: 0.46,
        elapsed: Duration::from_secs(8),
        status,
        num_line: 1,
        answers: Some(Answers {
            accept: Answer {
                label,
                on_press: Some(Message::Paused(!is_paused)),
            },
            cancel: Some(Answer {
                label: "Cancel",
                on_press: Some(Message::Cancelled),
            }),
            other: None,
        }),
    })
}
