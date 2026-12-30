//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Standard Library======================================================
use std::sync::Arc;

//==================================================================================================
// State
//==================================================================================================
// Declare Solids Such as Arrows Drawn with the Model in Colors of Their Own========================
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Solids {
    // Define the Corner Points and Their Unit Normals in the Global Coordinates X Y Z in Meters====
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,

    // Define the Triangles Wound Counterclockwise Seen from outside and the Color of Each==========
    pub triangles: Vec<[u32; 3]>,
    pub colors: Vec<[u8; 3]>,
}

// Declare the Colors of Faces and Edges by Number and the Solids Drawn with the Model==============
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Highlights {
    pub faces: Vec<(u32, [u8; 3])>,
    pub edges: Vec<(u32, [u8; 3])>,
    pub solids: Arc<Solids>,
}

impl Highlights {
    //==============================================================================================
    // Function Name: face
    //   Description: Get the color of a face or none when it is not highlighted.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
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
    pub fn edge(&self, id: u32) -> Option<[u8; 3]> {
        self.edges
            .iter()
            .rev()
            .find(|(found, _)| *found == id)
            .map(|(_, color)| *color)
    }
}

// Declare the Colors a Model Is Drawn With from 0 to 255 per Channel===============================
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelColors {
    // Define the Background Body and Lines Colors==================================================
    pub background: [u8; 3],
    pub body: [u8; 3],
    pub line: [u8; 3],
}
