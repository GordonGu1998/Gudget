//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Element;
use iced::widget::combo_box;

// Import the Dropdowns=============================================================================
use gudget::form::{
    FORM_ROW_SPACING, FormRow, get_dropdown_group, get_form, get_search_dropdown,
};
use gudget::plot::colormap::ColorMap;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Options to Search=====================================================================
const MATERIALS: [&str; 8] = [
    "Alumina",
    "Aluminum",
    "Bronze",
    "Copper",
    "Magnesium",
    "Nylon",
    "Steel",
    "Titanium",
];

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Chosen Color Map==================================================================
    pub color_map: ColorMap,

    // Keep the Options with the Text Typed into the Dropdown=======================================
    pub materials: combo_box::State<&'static str>,

    // Define the Chosen Material===================================================================
    pub material: Option<&'static str>,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            color_map: ColorMap::Viridis,
            materials: combo_box::State::new(MATERIALS.to_vec()),
            material: Some("Steel"),
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Color Map=========================================================
    ColorMapSelected(ColorMap),

    // Define the Message for the Material==========================================================
    MaterialSelected(&'static str),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::ColorMapSelected(color_map) => self.color_map = color_map,
            Message::MaterialSelected(material) => self.material = Some(material),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let color_map = get_dropdown_group(
            "Color Map:",
            &ColorMap::ALL[..],
            Some(self.color_map),
            Message::ColorMapSelected,
        );
        let search = get_search_dropdown(
            &self.materials,
            "Type to Search",
            self.material.as_ref(),
            Message::MaterialSelected,
        );
        let material = FormRow::new("Material:", search.into());
        get_form(vec![color_map.into(), material.into()], FORM_ROW_SPACING)
    }
}
