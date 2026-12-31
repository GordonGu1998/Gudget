//==================================================================================================
// Import
//==================================================================================================
// Import the Display Trait=========================================================================
use std::fmt::{self, Display};

// Import the Colors of the Tables==================================================================
use crate::colormap_data::{INFERNO, PLASMA, VIRIDIS};

//==================================================================================================
// Options
//==================================================================================================
// Declare the Color Maps===========================================================================
/// The color maps. Inferno, Plasma and Viridis use the color tables of Matplotlib.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMap {
    // Go from Black over Red to Light Yellow=======================================================
    /// From black over red to light yellow.
    Inferno,

    // Go from Dark Blue over Green to Dark Red=====================================================
    /// From dark blue over green to dark red.
    Jet,

    // Go from Dark Blue over Pink to Yellow========================================================
    /// From dark blue over pink to yellow.
    Plasma,

    // Go from Purple over Green to Yellow==========================================================
    /// From purple over green to yellow.
    Viridis,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl ColorMap {
    // Define the List of Color Maps for a Dropdown=================================================
    /// Every color map, for a dropdown.
    pub const ALL: [Self; 4] = [Self::Inferno, Self::Jet, Self::Plasma, Self::Viridis];

    //==============================================================================================
    // Function Name: get_rgb
    //   Description: Get the color of a share where a missing value counts as zero.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The color at a share from 0 to 1, as red, green and blue.
    pub fn get_rgb(self, share: f64) -> [u8; 3] {
        let share = if share.is_nan() {
            0.0
        } else {
            share.clamp(0.0, 1.0)
        };
        match self {
            Self::Inferno => get_table_rgb(&INFERNO, share),
            Self::Jet => [0.75, 0.5, 0.25]
                .map(|middle| (255.0 * (1.5 - 4.0 * (share - middle).abs()).clamp(0.0, 1.0)) as u8),
            Self::Plasma => get_table_rgb(&PLASMA, share),
            Self::Viridis => get_table_rgb(&VIRIDIS, share),
        }
    }
}

impl Display for ColorMap {
    //==============================================================================================
    // Function Name: fmt
    //   Description: Write the name of the color map.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Inferno => "Inferno",
            Self::Jet => "Jet",
            Self::Plasma => "Plasma",
            Self::Viridis => "Viridis",
        })
    }
}

//==================================================================================================
// Function Name: get_table_rgb
//   Description: Get the color of a share between the two nearest colors of a table.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_table_rgb(table: &[[u8; 3]; 256], share: f64) -> [u8; 3] {
    let place = 255.0 * share;
    let low = (place as usize).min(255);
    let high = (low + 1).min(255);
    let part = place - low as f64;
    std::array::from_fn(|index| {
        let (from, to) = (f64::from(table[low][index]), f64::from(table[high][index]));
        (from + part * (to - from)).round() as u8
    })
}
