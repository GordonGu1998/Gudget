//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Standard Library======================================================
use std::sync::Arc;

//==================================================================================================
// State
//==================================================================================================
// Declare Solids Such as Arrows Drawn with the Model in Colors of Their Own========================
/// Solids drawn beside a model in colors of their own, such as arrows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Solids {
    // Define the Corner Points and Their Unit Normals in the Global Coordinates X Y Z in Meters====
    /// The corner points, in meters.
    pub positions: Vec<[f32; 3]>,

    // Define the Unit Normal of Every Corner Point=================================================
    /// The unit normal of every corner point.
    pub normals: Vec<[f32; 3]>,

    // Define the Triangles Wound Counterclockwise Seen from outside and the Color of Each==========
    /// The corners of every triangle, counterclockwise seen from outside.
    pub triangles: Vec<[u32; 3]>,

    // Define the Color of Every Triangle===========================================================
    /// The color of every triangle, as red, green and blue.
    pub colors: Vec<[u8; 3]>,
}

// Declare the Colors of Faces and Edges by Number and the Solids Drawn with the Model==============
/// What stands out in a model.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Highlights {
    // Define the Face Numbers with Their Colors====================================================
    /// Face numbers with their colors. The last entry of a face counts.
    pub faces: Vec<(u32, [u8; 3])>,

    // Define the Line Numbers with Their Colors====================================================
    /// Line numbers with their colors. The last entry of a line counts.
    pub edges: Vec<(u32, [u8; 3])>,

    // Define the Solids Drawn beside the Model=====================================================
    /// The solids drawn beside the model.
    pub solids: Arc<Solids>,
}

impl Highlights {
    //==============================================================================================
    // Function Name: face
    //   Description: Get the color of a face or none when it is not highlighted.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The color of a face, or `None` when it does not stand out.
    pub fn face(&self, id: u32) -> Option<[u8; 3]> {
        self.faces
            .iter()
            .rev()
            .find(|(found, _)| *found == id)
            .map(|(_, color)| *color)
    }

    //==============================================================================================
    // Function Name: edge
    //   Description: Get the color of an edge or none when it is not highlighted.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The color of a line, or `None` when it does not stand out.
    pub fn edge(&self, id: u32) -> Option<[u8; 3]> {
        self.edges
            .iter()
            .rev()
            .find(|(found, _)| *found == id)
            .map(|(_, color)| *color)
    }
}

// Declare the Colors a Model Is Drawn With from 0 to 255 per Channel===============================
/// The colors of a model, as red, green and blue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelColors {
    // Define the Background Body and Lines Colors==================================================
    /// The color behind the model.
    pub background: [u8; 3],

    // Define the Color of the Faces================================================================
    /// The color of the faces.
    pub body: [u8; 3],

    // Define the Color of the Lines================================================================
    /// The color of the lines.
    pub line: [u8; 3],
}
