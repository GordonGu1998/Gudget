//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{
    Column, ComboBox, Space, button, checkbox, combo_box, container, pick_list, row, rule, slider,
    text, text_editor, text_input,
};
use iced::{Alignment, Element, Length, Size};

// Import Icons from the Lucide Icons Library=======================================================
use lucide_icons::Icon;

// Import the Icon Font=============================================================================
use crate::fonts;

// Import the Dropdown==============================================================================
use crate::dropdown::get_dropdown;

// Import the Mark of a Hint and the Room of a Sign=================================================
use crate::focus::HINT_MARK;
use crate::page_row::{PageRow, Split};
use crate::sign::SIGN_ROOM;

// Pass the Shared Sizes of a Form On===============================================================
pub use crate::sizes::{
    FORM_GAP, FORM_ROW_HEIGHT, FORM_ROW_SPACING, FORM_TEXT_PADDING, FORM_TEXT_SIZE,
};

// Import the Styles of the Controls from the Style Module==========================================
use crate::style::{
    CONTROL_BORDER_WIDTH, get_search_list_style, get_stepper_frame_style, get_stepper_style,
    get_text_area_style, get_text_box_style,
};

// Import the Measure of the Width a Form Needs=====================================================
use crate::whole::Whole;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Spacing between the Rows of a Form with Tall Controls=================================
/// Gap between two rows with tall controls.
pub const FORM_WIDE_ROW_SPACING: f32 = 20.0;

// Define the Width of a Text Box and of a Plus or Minus Button=====================================
/// Width of a text box.
pub const FORM_INPUT_WIDTH: f32 = FORM_TEXT_SIZE * 7.0;

// Define the Length of a Text Which Fits into Every Box============================================
const SHORT_TEXT: usize = 7;

// Define the Width of the Minus or the Plus Half of a Stepper======================================
const FORM_STEPPER_WIDTH: f32 = FORM_TEXT_SIZE * 1.6;

// Define the Width of a Slider Wide Enough for a Text Box and a Dropdown above or below It=========
/// Width of a slider, which is also the width of a dropdown with search.
pub const FORM_SLIDER_WIDTH: f32 = FORM_INPUT_WIDTH * 2.0;

// Define the Width of a Slider beside a Text Box===================================================
const FORM_SHORT_SLIDER_WIDTH: f32 = FORM_INPUT_WIDTH * 1.25;

// Define the Number of Steps of a Slider Whose Step Cannot Be Used=================================
const FORM_SLIDER_STEPS: f64 = 100.0;

// Define the Gap between a Control and the Information Icon after It===============================
const FORM_INFO_GAP: f32 = FORM_GAP * 0.5;

// Define the Width Portion of the Empty Cell on Each Side of a Form================================
const FORM_MARGIN_PORTION: u16 = 1;

//==================================================================================================
// State
//==================================================================================================
// Declare the Label the Hint and the Value Shown in the Text Box of a Form Row=====================
/// The texts of a row with a text box.
#[derive(Debug, Clone, Copy)]
pub struct FieldText<'a> {
    // Define the Label on the Left=================================================================
    /// The label on the left.
    pub label: &'a str,

    // Define the Gray Text in the Box While It Is Empty============================================
    /// The gray text in the box while it is empty.
    pub hint: &'a str,

    // Define the Text in the Box===================================================================
    /// The text in the box.
    pub value: &'a str,
}

// Declare the Unit Dropdown of a Form Row Options Selection and the Message for a New Choice=======
/// The unit dropdown of a row.
pub struct UnitChoice<'a, U, F> {
    // Define the Units on the List=================================================================
    /// The units to choose from.
    pub options: &'a [U],

    // Define the Chosen Unit=======================================================================
    /// The chosen unit.
    pub selected: Option<U>,

    // Define the Message for a New Unit============================================================
    /// Makes the message for a new unit.
    pub on_selected: F,
}

// Declare the Ends the Step and the Value of a Slider with Decimals================================
/// The range and the value of a slider with decimals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderScale {
    // Define the Value at the Left End=============================================================
    /// The value at the left end.
    pub lowest: f64,

    // Define the Value at the Right End============================================================
    /// The value at the right end.
    pub highest: f64,

    // Define the Distance between Two Stops========================================================
    /// The distance between two stops.
    pub step: f64,

    // Define the Value of the Slider Now===========================================================
    /// The value of the slider now.
    pub value: f64,
}

// Declare a Form Row the Label Cell and the Control Cell with Its Optional Information Icon========
/// One row of a form, with a label and a control.
pub struct FormRow<'a, Message> {
    // Define the Label on the Left=================================================================
    label: Element<'a, Message>,

    // Define the Control on the Right==============================================================
    control: Element<'a, Message>,
}

// Declare an Item of a Form a Row or a Control Only Line Such as a Connector=======================
/// One line of a form.
pub enum FormItem<'a, Message> {
    // Define a Label with Its Control==============================================================
    /// A label with its control.
    Row(FormRow<'a, Message>),

    // Define a Control without a Label=============================================================
    /// A control without a label.
    Aside {
        // Define the Control-----------------------------------------------------------------------
        /// The control.
        control: Element<'a, Message>,
        // Define the Height of the Line------------------------------------------------------------
        /// The height of the line.
        height: f32,
    },
}

impl<'a, Message: 'a> FormRow<'a, Message> {
    //==============================================================================================
    // Function Name: new
    //   Description: Get a form row from its label text and its control.
    //     Edit Date: Dec 3rd, 2026.
    //==============================================================================================
    /// A row from a label and any control.
    pub fn new(label: &'a str, control: Element<'a, Message>) -> Self {
        Self {
            label: container(text(label).size(FORM_TEXT_SIZE))
                .height(Length::Fixed(FORM_ROW_HEIGHT))
                .align_y(Alignment::Center)
                .into(),
            control: container(control)
                .height(Length::Fixed(FORM_ROW_HEIGHT))
                .align_y(Alignment::Center)
                .into(),
        }
    }
}

impl<'a, Message: 'a> FormRow<'a, Message> {
    //==============================================================================================
    // Function Name: with_info
    //   Description: Put an information icon right after the control of the row.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    /// Puts an information icon after the control.
    ///
    /// Make the icon with [`get_info_icon`](crate::help::get_info_icon).
    pub fn with_info(self, info: Element<'a, Message>) -> Self {
        let control = PageRow::new(Split::Controls(FORM_INFO_GAP), self.control, info);
        let control = container(Element::from(control))
            .height(Length::Fixed(FORM_ROW_HEIGHT))
            .into();
        Self { control, ..self }
    }
}

// Convert a Form Row into a Form Item==============================================================
impl<'a, Message> From<FormRow<'a, Message>> for FormItem<'a, Message> {
    //==============================================================================================
    // Function Name: from
    //   Description: Convert a form row into a form item.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn from(row: FormRow<'a, Message>) -> Self {
        FormItem::Row(row)
    }
}

//==================================================================================================
// Function Name: get_present_rows
//   Description: Keep the rows that apply to the current selection as the items of a form.
//     Edit Date: Nov 27th, 2026.
//==================================================================================================
/// Collects the rows that are not `None`.
///
/// Use it for a form whose rows depend on a choice.
pub fn get_present_rows<'a, Message, const N: usize>(
    rows: [Option<FormRow<'a, Message>>; N],
) -> Vec<FormItem<'a, Message>> {
    rows.into_iter().flatten().map(Into::into).collect()
}

//==================================================================================================
// Function Name: get_form
//   Description: Generate a form with label and control columns of equal blank margins.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// A form centered in its card, with labels aligned right and controls aligned left.
///
/// The standard `spacing` is [`FORM_ROW_SPACING`].
pub fn get_form<'a, Message: 'a>(
    items: Vec<FormItem<'a, Message>>,
    spacing: f32,
) -> Element<'a, Message> {
    // Split the Items into the Cells of the Label and Control Columns==============================
    let mut labels: Vec<Element<'a, Message>> = Vec::with_capacity(items.len());
    let mut controls: Vec<Element<'a, Message>> = Vec::with_capacity(items.len());
    for item in items {
        match item {
            FormItem::Row(FormRow { label, control }) => {
                labels.push(label);
                controls.push(control);
            }
            FormItem::Aside { control, height } => {
                labels.push(Space::new().height(Length::Fixed(height)).into());
                controls.push(container(control).height(Length::Fixed(height)).into());
            }
        }
    }

    // Define the Label Column Which Takes the Width of the Longest Label===========================
    let label_column = Column::with_children(labels)
        .spacing(spacing)
        .align_x(Alignment::End);

    // Define the Control Column Which Takes the Width of the Widest Control========================
    let control_column = Column::with_children(controls).spacing(spacing);

    // Return the Columns between the Two Empty Cells Which Take No Gaps of Their Own===============
    let columns = row![label_column, control_column].spacing(FORM_GAP);
    let margin = || Space::new().width(Length::FillPortion(FORM_MARGIN_PORTION));
    let form = row![margin(), columns, margin()].width(Length::Fill);
    Whole::new(form).into()
}

//==================================================================================================
// Function Name: get_control_row
//   Description: Generate the two control cells of a form row side by side.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// Two controls side by side in one row.
///
/// In a card too narrow for both, the first one gets shorter.
pub fn get_control_row<'a, Message: 'a>(cells: [Element<'a, Message>; 2]) -> Element<'a, Message> {
    let [first, last] = cells;
    PageRow::new(Split::Controls(FORM_GAP), first, last).into()
}

//==================================================================================================
// Function Name: get_box_width
//   Description: Get the width of a text box which grows with a long text.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_box_width(value: &str, room: f32) -> f32 {
    if value.len() <= SHORT_TEXT {
        return FORM_INPUT_WIDTH;
    }
    let text = fonts::get_text_width(value, FORM_TEXT_SIZE, fonts::REGULAR);
    (text + 2.0 * room)
        .clamp(FORM_INPUT_WIDTH, 2.0 * FORM_INPUT_WIDTH)
        .ceil()
}

//==================================================================================================
// Function Name: get_read_only_box
//   Description: Generate a text box whose text the user cannot change.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_read_only_box<'a, Message: Clone + 'a>(value: &str) -> text_input::TextInput<'a, Message> {
    let width = get_box_width(value, FORM_TEXT_PADDING + CONTROL_BORDER_WIDTH);
    get_text_box("", value).width(Length::Fixed(width))
}

//==================================================================================================
// Function Name: get_text_box
//   Description: Generate a text box of the standard width with centered text.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// A text box of the standard width.
///
/// It is read-only until it gets a message with `on_input`.
pub fn get_text_box<'a, Message: Clone + 'a>(
    hint: &str,
    value: &str,
) -> text_input::TextInput<'a, Message> {
    text_input(&format!("{hint}{HINT_MARK}"), value)
        .padding(FORM_TEXT_PADDING)
        .size(FORM_TEXT_SIZE)
        .align_x(Alignment::Center)
        .width(Length::Fixed(get_box_width(value, SIGN_ROOM)))
        .style(get_text_box_style)
}

//==================================================================================================
// Function Name: get_centered_under_input
//   Description: Center an element under the text boxes of the form rows above and below it.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// Centers an element under the text boxes of a form.
pub fn get_centered_under_input<'a, Message: 'a>(
    element: Element<'a, Message>,
) -> Element<'a, Message> {
    container(element)
        .width(Length::Fixed(FORM_INPUT_WIDTH))
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .into()
}

//==================================================================================================
// Function Name: get_card_note
//   Description: Generate the short centered note a card shows for the rows it drops.
//     Edit Date: Dec 8th, 2026.
//==================================================================================================
/// A small gray note centered in a card.
pub fn get_card_note<'a, Message: 'a>(note: &'a str) -> Element<'a, Message> {
    text(note)
        .size(FORM_TEXT_SIZE * 0.8)
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .style(text::secondary)
        .into()
}

//==================================================================================================
// Function Name: get_integer_group
//   Description: Generate a group of widgets for integer input.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// A row for a whole number with a minus and a plus button.
///
/// `on_submit` is sent for Enter. In a window from [`get_frame`](crate::page::get_frame), leaving a
/// changed text with the Tab key or a press elsewhere sends it too, and Escape brings the text
/// confirmed last back.
pub fn get_integer_group<'a, Message>(
    field: FieldText<'a>,
    on_minus_pressed: Message,
    on_plus_pressed: Message,
    on_input: fn(String) -> Message,
    on_submit: Message,
) -> FormRow<'a, Message>
where
    Message: Clone + 'a,
{
    let FieldText { label, hint, value } = field;

    // Define the Integer Input=====================================================================
    let input_text = get_text_box(hint, value)
        .on_input(on_input)
        .on_submit(on_submit);

    // Define the Minus and the Plus Halves of the Stepper==========================================
    let half = |icon: Icon, on_press: Message, is_first: bool| {
        button(
            text(icon.unicode())
                .font(fonts::ICON)
                .size(FORM_TEXT_SIZE * 0.9)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .on_press(on_press)
        .padding(0)
        .width(Length::Fixed(FORM_STEPPER_WIDTH))
        .height(Length::Fill)
        .style(get_stepper_style(is_first))
    };

    // Join the Halves in One Frame with a Divider between Them=====================================
    let stepper = container(row![
        half(Icon::Minus, on_minus_pressed, true),
        rule::vertical(CONTROL_BORDER_WIDTH),
        half(Icon::Plus, on_plus_pressed, false),
    ])
    .height(Length::Fixed(FORM_ROW_HEIGHT))
    .padding(CONTROL_BORDER_WIDTH)
    .style(get_stepper_frame_style);

    // Define the Layout============================================================================
    FormRow::new(label, get_control_row([input_text.into(), stepper.into()]))
}

//==================================================================================================
// Function Name: get_slider_group
//   Description: Generate a slider with a stop at every level from the lowest one on.
//     Edit Date: Dec 27th, 2026.
//==================================================================================================
/// A row with a slider that stops at every whole number.
pub fn get_slider_group<'a, Message>(
    label: &'a str,
    (lowest, highest): (u8, u8),
    value: u8,
    on_change: fn(u8) -> Message,
) -> FormRow<'a, Message>
where
    Message: Clone + 'a,
{
    let control = slider(lowest..=highest, value, on_change)
        .step(1_u8)
        .width(Length::Fixed(FORM_SLIDER_WIDTH));
    FormRow::new(label, control.into())
}

//==================================================================================================
// Function Name: get_decimal_slider_group
//   Description: Generate a slider with decimals beside a text box for an exact value.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A row with a slider and a text box for an exact value.
///
/// `on_submit` is sent for Enter. In a window from [`get_frame`](crate::page::get_frame), leaving a
/// changed text with the Tab key or a press elsewhere sends it too, and Escape brings the text
/// confirmed last back.
pub fn get_decimal_slider_group<'a, Message>(
    field: FieldText<'a>,
    scale: SliderScale,
    on_moved: fn(f64) -> Message,
    on_input: fn(String) -> Message,
    on_submit: Message,
) -> FormRow<'a, Message>
where
    Message: Clone + 'a,
{
    let FieldText { label, hint, value } = field;

    // Replace the Ends the Step and the Value the Slider Cannot Use================================
    let get_finite = |value: f64, other: f64| if value.is_finite() { value } else { other };
    let lowest = get_finite(scale.lowest, 0.0);
    let highest = get_finite(scale.highest, lowest).max(lowest);
    let step = if scale.step.is_finite() && scale.step > 0.0 {
        scale.step
    } else {
        ((highest - lowest) / FORM_SLIDER_STEPS).max(f64::MIN_POSITIVE)
    };
    let place = get_finite(scale.value, lowest).clamp(lowest, highest);

    // Define the Slider and the Text Box===========================================================
    let slider = slider(lowest..=highest, place, on_moved)
        .step(step)
        .width(Length::Fixed(FORM_SHORT_SLIDER_WIDTH));
    let input_text = get_text_box(hint, value)
        .on_input(on_input)
        .on_submit(on_submit);
    FormRow::new(label, get_control_row([slider.into(), input_text.into()]))
}

//==================================================================================================
// Function Name: get_unit_dropdown
//   Description: Generate the one dropdown of every form with the width of its longest option.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// A dropdown as wide as its longest option.
pub fn get_unit_dropdown<'a, Message, T>(
    options: &'a [T],
    selected: Option<T>,
    on_selected: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: ToString + PartialEq + Clone + 'a,
{
    let look = (None, FORM_TEXT_PADDING.into());
    get_dropdown(
        options,
        selected,
        on_selected,
        look,
        pick_list::Handle::default(),
    )
}

//==================================================================================================
// Function Name: get_search_dropdown
//   Description: Generate a dropdown which shows only the options with the text typed into it.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// A dropdown for a long list, which shows only the options with the typed text.
pub fn get_search_dropdown<'a, Message, T>(
    options: &'a combo_box::State<T>,
    hint: &str,
    selected: Option<&T>,
    on_selected: impl Fn(T) -> Message + 'static,
) -> ComboBox<'a, T, Message>
where
    Message: Clone + 'a,
    T: std::fmt::Display + Clone + 'static,
{
    combo_box(options, hint, selected, on_selected)
        .padding(FORM_TEXT_PADDING)
        .size(FORM_TEXT_SIZE)
        .width(Length::Fixed(FORM_SLIDER_WIDTH))
        .input_style(get_text_box_style)
        .menu_style(get_search_list_style)
}

//==================================================================================================
// Function Name: get_text_area
//   Description: Generate a box for a text of several lines with a given height.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// A text box with several lines and a height of your choice.
pub fn get_text_area<'a, Message: Clone + 'a>(
    content: &'a text_editor::Content,
    hint: &'a str,
    height: f32,
    on_action: impl Fn(text_editor::Action) -> Message + 'a,
) -> Element<'a, Message> {
    let area = text_editor(content)
        .placeholder(hint)
        .on_action(on_action)
        .padding(FORM_TEXT_PADDING * 2.0)
        .size(FORM_TEXT_SIZE)
        .height(Length::Fixed(height))
        .style(get_text_area_style);
    Whole::new_area(area, Size::new(FORM_INPUT_WIDTH, height)).into()
}

//==================================================================================================
// Function Name: get_dropdown_group
//   Description: Generate a group of widgets for dropdown selection as wide as its longest option.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// A row with a dropdown.
pub fn get_dropdown_group<'a, Message, T>(
    label: &'a str,
    options: &'a [T],
    selected: Option<T>,
    on_selected: impl Fn(T) -> Message + 'a,
) -> FormRow<'a, Message>
where
    Message: Clone + 'a,
    T: ToString + PartialEq + Clone + 'a,
{
    // Define the Dropdown Whose Shrink Width Fits Its Longest Option Plus the Arrow================
    let drop_down = get_unit_dropdown(options, selected, on_selected);

    // Define the Layout============================================================================
    FormRow::new(label, drop_down)
}

//==================================================================================================
// Function Name: get_float_group
//   Description: Generate a group of widgets for float input without unit selection.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// A row for a number without a unit.
///
/// `on_submit` is sent for Enter. In a window from [`get_frame`](crate::page::get_frame), leaving a
/// changed text with the Tab key or a press elsewhere sends it too, and Escape brings the text
/// confirmed last back.
pub fn get_float_group<'a, Message>(
    field: FieldText<'a>,
    on_input: fn(String) -> Message,
    on_submit: Message,
) -> FormRow<'a, Message>
where
    Message: Clone + 'a,
{
    let FieldText { label, hint, value } = field;

    // Define the Float Input=======================================================================
    let input_text = get_text_box(hint, value)
        .on_input(on_input)
        .on_submit(on_submit);

    // Define the Layout============================================================================
    FormRow::new(label, input_text.into())
}

//==================================================================================================
// Function Name: get_read_only_group
//   Description: Generate a label and a text that cannot be edited.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// A row with a value that cannot be edited.
pub fn get_read_only_group<'a, Message: Clone + 'a>(
    label: &'a str,
    value: &'a str,
) -> FormRow<'a, Message> {
    FormRow::new(label, get_read_only_box(value).into())
}

//==================================================================================================
// Function Name: get_read_only_unit_row
//   Description: Generate a row of a label with a read-only value and a unit dropdown.
//     Edit Date: Nov 24th, 2026.
//==================================================================================================
/// A row with a value that cannot be edited and a dropdown for its unit.
///
/// It takes a constant list of units. [`get_read_only_group_unit`] takes any list.
pub fn get_read_only_unit_row<'a, Message, U, F>(
    label: &'a str,
    value: &'a str,
    options: &'static [U],
    selected: U,
    on_selected: F,
) -> FormRow<'a, Message>
where
    Message: Clone + 'a,
    U: ToString + PartialEq + Clone + 'static,
    F: Fn(U) -> Message + 'a,
{
    get_read_only_group_unit(
        label,
        value,
        UnitChoice {
            options,
            selected: Some(selected),
            on_selected,
        },
    )
}

//==================================================================================================
// Function Name: get_read_only_group_unit
//   Description: Generate a label a text that cannot be edited and a unit selector.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// A row with a value that cannot be edited and a dropdown for its unit.
pub fn get_read_only_group_unit<'a, Message, U, F>(
    label: &'a str,
    value: &'a str,
    unit: UnitChoice<'a, U, F>,
) -> FormRow<'a, Message>
where
    Message: Clone + 'a,
    U: ToString + PartialEq + Clone + 'a,
    F: Fn(U) -> Message + 'a,
{
    let UnitChoice {
        options,
        selected,
        on_selected,
    } = unit;

    // Define the Read-Only Text Which Has No Input Handler and So Cannot Be Edited=================
    let output_text = get_read_only_box(value);

    // Define the Unit==============================================================================
    let unit = get_unit_dropdown(options, selected, on_selected);

    // Define the Layout============================================================================
    FormRow::new(label, get_control_row([output_text.into(), unit]))
}

//==================================================================================================
// Function Name: get_float_group_unit
//   Description: Generate a group of widgets for float input with unit selection.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// A row for a number with a dropdown for its unit.
///
/// `on_submit` is sent for Enter. In a window from [`get_frame`](crate::page::get_frame), leaving a
/// changed text with the Tab key or a press elsewhere sends it too, and Escape brings the text
/// confirmed last back.
pub fn get_float_group_unit<'a, Message, U, F>(
    field: FieldText<'a>,
    on_input: impl Fn(String) -> Message + 'a,
    on_submit: Message,
    unit: UnitChoice<'a, U, F>,
) -> FormRow<'a, Message>
where
    Message: Clone + 'a,
    U: ToString + PartialEq + Clone + 'a,
    F: Fn(U) -> Message + 'a,
{
    let FieldText { label, hint, value } = field;
    let UnitChoice {
        options,
        selected,
        on_selected,
    } = unit;

    // Define the Float Input=======================================================================
    let input_text = get_text_box(hint, value)
        .on_input(on_input)
        .on_submit(on_submit);

    // Define the Unit==============================================================================
    let unit = get_unit_dropdown(options, selected, on_selected);

    // Define the Layout============================================================================
    FormRow::new(label, get_control_row([input_text.into(), unit]))
}

//==================================================================================================
// Function Name: get_checkbox
//   Description: Generate a checkbox with a label in the height of a form row.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
/// A checkbox with its label.
///
/// It is dimmed without a message.
pub fn get_checkbox<'a, Message: 'a>(
    label: &'a str,
    is_on: bool,
    on_toggle: Option<fn(bool) -> Message>,
) -> Element<'a, Message> {
    // Dim the Checkbox When It Has No Message======================================================
    let control = checkbox(is_on)
        .label(label)
        .text_size(FORM_TEXT_SIZE)
        .on_toggle_maybe(on_toggle);
    container(control)
        .height(Length::Fixed(FORM_ROW_HEIGHT))
        .align_y(Alignment::Center)
        .into()
}
