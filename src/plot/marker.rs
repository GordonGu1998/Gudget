//==================================================================================================
// Import
//==================================================================================================
// Import Modules from the Standard Library=========================================================
use std::fmt::{Display, Formatter, Result};

//==================================================================================================
// Options
//==================================================================================================
// Declare Options==================================================================================
/// The shape of a marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerType {
    // Draw a Filled Circle=========================================================================
    /// A filled circle.
    Circle,

    // Draw a Cross=================================================================================
    /// A cross.
    Cross,

    // Draw a Filled Triangle=======================================================================
    /// A filled triangle.
    Triangle,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl MarkerType {
    // Define the List of Options to Populate the Pick List=========================================
    /// Every shape, for a dropdown.
    pub const ALL: [MarkerType; 3] = [MarkerType::Circle, MarkerType::Cross, MarkerType::Triangle];
}

// Define the Implementation of the Display Trait===================================================
impl Display for MarkerType {
    //==============================================================================================
    // Function Name: fmt
    //   Description: Write the display name of the marker type.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(match self {
            Self::Circle => "Circle",
            Self::Cross => "Cross",
            Self::Triangle => "Triangle",
        })
    }
}
