// Copy the Offscreen Image into the Pass of the Window with Every Four Pixels Averaged=============

@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;
// Define the Flag of a Window Which Encodes the Colors Written into It=============================
@group(0) @binding(2) var<uniform> flags: vec4<f32>;

struct BlitOut {
    // Define the Place on the Screen===============================================================
    @builtin(position) position: vec4<f32>,
    // Define the Place in the Image from 0 to 1====================================================
    @location(0) uv: vec2<f32>,
};

//==================================================================================================
// Function Name: vs_blit
//   Description: Place a corner of a quad over the whole window.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
@vertex
fn vs_blit(@builtin(vertex_index) index: u32) -> BlitOut {
    var points = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let point = points[index];
    var out: BlitOut;
    out.position = vec4<f32>(point, 0.0, 1.0);
    out.uv = vec2<f32>(0.5 * point.x + 0.5, 0.5 - 0.5 * point.y);
    return out;
}

//==================================================================================================
// Function Name: to_linear
//   Description: Undo the encoding of a color for a window which encodes it again.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn to_linear(encoded: vec3<f32>) -> vec3<f32> {
    let low = encoded / 12.92;
    let high = pow((encoded + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4));
    return select(high, low, encoded <= vec3<f32>(0.04045));
}

//==================================================================================================
// Function Name: fs_blit
//   Description: Get the average color of four pixels.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
@fragment
fn fs_blit(in: BlitOut) -> @location(0) vec4<f32> {
    let color = textureSample(image, image_sampler, in.uv).rgb;
    if flags.x > 0.5 {
        return vec4<f32>(to_linear(color), 1.0);
    }
    return vec4<f32>(color, 1.0);
}
