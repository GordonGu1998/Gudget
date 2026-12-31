//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Element;

// Import the Table=================================================================================
use gudget::form::{FORM_INPUT_WIDTH, get_text_box};
use gudget::table::{TableColumn, TableRow, get_numbered_table};

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Texts of Every Row================================================================
    pub gears: Vec<[String; 2]>,

    // Define the Pressed Row=======================================================================
    pub selected: Option<usize>,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        let gears = [["18", "48.0"], ["24", "64.0"], ["36", "96.0"]];
        Self {
            gears: gears.map(|gear| gear.map(String::from)).to_vec(),
            selected: Some(1),
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for a Typed Cell==========================================================
    CellChanged(usize, usize, String),

    // Define the Message for a Pressed Row=========================================================
    RowPressed(usize),

    // Define the Message for a Deleted Row=========================================================
    RowDeleted(usize),

    // Define the Message for an Added Row==========================================================
    RowAdded,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::CellChanged(row, column, text) => self.gears[row][column] = text,
            Message::RowPressed(row) => self.selected = Some(row),
            Message::RowDeleted(row) => {
                self.gears.remove(row);
                self.selected = None;
            }
            Message::RowAdded => self.gears.push(Default::default()),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let columns = ["Teeth", "Radius [mm]"].map(|title| TableColumn {
            title: String::from(title),
            width: FORM_INPUT_WIDTH,
        });
        let rows = self.gears.iter().enumerate().map(|(row, gear)| {
            let cells = gear.iter().enumerate().map(|(column, value)| {
                get_text_box("Float", value)
                    .on_input(move |text| Message::CellChanged(row, column, text))
                    .into()
            });
            TableRow {
                cells: cells.collect(),
                is_selected: self.selected == Some(row),
                on_pressed: Message::RowPressed(row),
                on_deleted: Message::RowDeleted(row),
            }
        });
        get_numbered_table(&columns, rows.collect(), Message::RowAdded)
    }
}
