// Draw the Model with Lit Triangles and Lines into an Offscreen Texture============================

struct Scene {
    // Define the Place of the World on the Screen==================================================
    view_proj: mat4x4<f32>,
    // Define the Place of the Camera===============================================================
    eye: vec4<f32>,
    // Define the Color of the Faces================================================================
    body: vec4<f32>,
    // Define the Color of the Lines================================================================
    line_color: vec4<f32>,
    // Define the Half Line Width in Pixels the Viewport Size and the Depth Bias of the Lines=======
    params: vec4<f32>,
    // Define the Frame of the Screen in the World to the Right Up and Forward into the Screen======
    right: vec4<f32>,
    // Define the Direction Up----------------------------------------------------------------------
    up: vec4<f32>,
    // Define the Direction into the Screen---------------------------------------------------------
    forward: vec4<f32>,
};

@group(0) @binding(0) var<uniform> scene: Scene;

struct TriangleOut {
    // Define the Place on the Screen===============================================================
    @builtin(position) position: vec4<f32>,
    // Define the Brightness========================================================================
    @location(0) light: f32,
    // Define the Color of the Face=================================================================
    @location(1) body: vec3<f32>,
};

//==================================================================================================
// Function Name: get_light
//   Description: Get the light of a face from the base the sky the key light and the fill.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_light(normal: vec3<f32>) -> f32 {
    let seen = vec3<f32>(
        dot(normal, scene.right.xyz),
        dot(normal, scene.up.xyz),
        -dot(normal, scene.forward.xyz),
    );
    let key = max(dot(seen, KEY_DIRECTION), 0.0);
    let fill = max(dot(seen, FILL_DIRECTION), 0.0);
    return clamp(
        LIGHT_AMBIENT + LIGHT_SKY * seen.y + LIGHT_KEY * key + LIGHT_FILL * fill,
        0.0,
        1.0,
    );
}

//==================================================================================================
// Function Name: vs_triangle
//   Description: Place a corner of a triangle in the view with its normal and color.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
@vertex
fn vs_triangle(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tint: vec4<f32>,
) -> TriangleOut {
    var out: TriangleOut;
    out.position = scene.view_proj * vec4<f32>(position, 1.0);
    // Take a Corner Color Marked by a Share above One with Only a Share of the Studio Light========
    let is_colored = tint.w > 1.5;
    let light = get_light(normal);
    out.light = select(light, 1.0 - COLOR_SHADE_SHARE + COLOR_SHADE_SHARE * light, is_colored);
    // Mix the Tint a Highlight Color and Its Share Zero for a Face That Is Not Highlighted=========
    out.body = select(mix(scene.body.rgb, tint.rgb, tint.w), tint.rgb, is_colored);
    return out;
}

//==================================================================================================
// Function Name: fs_triangle
//   Description: Color a pixel of a triangle by its light.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
@fragment
fn fs_triangle(in: TriangleOut) -> @location(0) vec4<f32> {
    return vec4<f32>(in.body * in.light, 1.0);
}

struct LineOut {
    // Define the Place on the Screen===============================================================
    @builtin(position) position: vec4<f32>,
    // Define the Color of the Line=================================================================
    @location(0) color: vec3<f32>,
};

//==================================================================================================
// Function Name: vs_line
//   Description: Place a corner of a line drawn as a quad a half width longer at both ends.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
@vertex
fn vs_line(
    @builtin(vertex_index) corner: u32,
    @location(0) a: vec4<f32>,
    @location(1) b: vec4<f32>,
    @location(2) highlight: vec4<f32>,
) -> LineOut {
    let half_size = 0.5 * scene.params.yz;
    let pa = a.xy / a.w * half_size;
    let pb = b.xy / b.w * half_size;
    var along = pb - pa;
    let length_ab = length(along);
    if length_ab > 1.0e-6 {
        along = along / length_ab;
    } else {
        along = vec2<f32>(1.0, 0.0);
    }
    let across = vec2<f32>(-along.y, along.x);
    var ends = array<f32, 6>(0.0, 0.0, 1.0, 1.0, 0.0, 1.0);
    var sides = array<f32, 6>(-1.0, 1.0, -1.0, -1.0, 1.0, 1.0);
    let end = ends[corner];
    let side = sides[corner];
    // Highlight a Line by a Color and a Width Factor above Zero in the Last Value==================
    let is_highlighted = highlight.w > 0.0;
    let half_width = scene.params.x * select(1.0, highlight.w, is_highlighted);
    let centre = mix(pa, pb, end);
    let point = centre + (end * 2.0 - 1.0) * half_width * along + side * half_width * across;
    let depth = mix((a.z - scene.params.w) / a.w, (b.z - scene.params.w) / b.w, end);
    var out: LineOut;
    out.position = vec4<f32>(point / half_size, max(depth, 0.0), 1.0);
    out.color = select(scene.line_color.rgb, highlight.rgb, is_highlighted);
    return out;
}

//==================================================================================================
// Function Name: fs_line
//   Description: Color a pixel of a line.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
@fragment
fn fs_line(in: LineOut) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
