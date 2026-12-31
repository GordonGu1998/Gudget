//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::input_method;
use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{self, Key, Location, Modifiers};
use iced::{Event, mouse, touch};

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: is_press
//   Description: Check whether an event is a press of the left mouse button or of a finger.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub fn is_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

//==================================================================================================
// Function Name: is_typing
//   Description: Check whether an event writes into a text box or moves its cursor.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub fn is_typing(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed { .. })
            | Event::InputMethod(input_method::Event::Preedit(..) | input_method::Event::Commit(_))
    )
}

//==================================================================================================
// Function Name: is_key
//   Description: Check whether an event is a press of a named key.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub fn is_key(event: &Event, name: Named) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(named),
            ..
        }) if *named == name
    )
}

//==================================================================================================
// Function Name: is_tab
//   Description: Tell whether an event is the Tab key and whether Shift turns it back.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub fn is_tab(event: &Event) -> Option<bool> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Tab),
            modifiers,
            ..
        }) if (*modifiers - Modifiers::SHIFT).is_empty() => Some(modifiers.shift()),
        _ => None,
    }
}

//==================================================================================================
// Function Name: get_enter
//   Description: Get the Enter key with which a text box confirms its text.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub fn get_enter() -> Event {
    let key = Key::Named(Named::Enter);
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Code(Code::Enter),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat: false,
    })
}

//==================================================================================================
// Function Name: get_text_event
//   Description: Get the event which writes a whole text into a box.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub fn get_text_event(text: String) -> Event {
    Event::InputMethod(input_method::Event::Commit(text))
}

//==================================================================================================
// Function Name: is_release
//   Description: Check whether an event is the release of the left mouse button or of a finger.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub fn is_release(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. })
    )
}
