//==================================================================================================
// Constants
//==================================================================================================
// Define the Lower Case Name Parts of the Software Adapters Drawn on the Processor=================
const SOFTWARE_ADAPTERS: [&str; 4] = [
    "llvmpipe",
    "lavapipe",
    "swiftshader",
    "microsoft basic render",
];

//==================================================================================================
// Options
//==================================================================================================
// Declare Whether the Graphics Card or the Processor Draws the Model===============================
/// What draws a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderBackend {
    // Define the Graphics Card Doing the Work through the Shader Widget============================
    /// The graphics card.
    Gpu,

    // Define the Processor Doing the Work with the Software Rasterizer=============================
    /// The processor, for a computer without a usable graphics card.
    Cpu,
}

//==================================================================================================
// Function Name: get_render_backend
//   Description: Decide the 3D model renderer from the window graphics backend and adapter name.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Chooses between the graphics card and the processor.
///
/// `backend` and `adapter` are the names Iced reports for its graphics. `forced` can be `cpu` or
/// `gpu` to overrule the choice.
pub fn get_render_backend(backend: &str, adapter: &str, forced: Option<&str>) -> RenderBackend {
    match forced.map(str::to_ascii_lowercase).as_deref() {
        Some("cpu") => return RenderBackend::Cpu,
        Some("gpu") => return RenderBackend::Gpu,
        _ => {}
    }
    // Take Every Software Adapter for the Processor Whatever Its Backend===========================
    let name = adapter.to_ascii_lowercase();
    if SOFTWARE_ADAPTERS.iter().any(|part| name.contains(part)) {
        return RenderBackend::Cpu;
    }
    match backend.to_ascii_lowercase().as_str() {
        "metal" | "dx12" | "vulkan" | "gl" => RenderBackend::Gpu,
        _ => RenderBackend::Cpu,
    }
}
