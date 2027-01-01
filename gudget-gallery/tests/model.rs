//==================================================================================================
// Import
//==================================================================================================
// Import the 3D Model under Test===================================================================
use gudget::fonts;
use gudget::model::camera::{
    Camera, get_axes, get_fitted_camera, get_view_projection, orbit, pan, transform, zoom,
};
use gudget::model::highlight::{Highlights, ModelColors, Solids};
use gudget::model::mesh::{Mesh3D, SilhouetteEdge, get_empty_mesh, push_triangle, set_bounds};
use gudget::model::model_view::{ModelDisplay, ModelView, ViewParts};
use gudget::model::pick::{pick_edge, pick_face, pick_point};
use gudget::model::rasterizer::get_model_image;
use gudget::model::render_backend::{RenderBackend, get_render_backend};
use gudget::model::triangle_mesh::get_triangle_mesh;
use gudget::model::viewport::ViewportEvent;
use gudget_gallery::model::{GearShape, ModelKind, ModelMessage, ModelPage, TOP_FACE, get_gear};

// Import Components from the Iced Library==========================================================
use iced::keyboard::{self, Modifiers};
use iced::mouse::{self, Button, ScrollDelta};
use iced::{Color, Element, Event, Point, Size, Theme};

// Import the Window without a Screen===============================================================
use iced_test::core::{clipboard, renderer, renderer::Headless};
use iced_test::runtime::{UserInterface, user_interface::Cache};

// Import Components from the Standard Library======================================================
use std::f64::consts::TAU;
use std::sync::Arc;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Colors of the Pictures================================================================
const COLORS: ModelColors = ModelColors {
    background: [255, 255, 255],
    body: [140, 150, 170],
    line: [0, 0, 0],
};

// Define the Side of the Pictures and of the Window in Pixels======================================
const SIDE: usize = 240;
const VIEWPORT: (f64, f64) = (1.0, SIDE as f64);

// Define a Color for Each of the Six Faces of the Box==============================================
const FACE_COLORS: [[u8; 3]; 6] = [
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [255, 255, 0],
    [0, 255, 255],
    [255, 0, 255],
];

//==================================================================================================
// Helper Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_box
//   Description: Make a box whose six sides are faces of their own in the order of X Y and Z.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_box(half: [f64; 3]) -> Mesh3D {
    let mut triangles = Vec::new();
    for axis in 0..3 {
        for sign in [-1.0, 1.0] {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let corner = |a: f64, b: f64| {
                let mut point = [0.0; 3];
                point[axis] = sign * half[axis];
                point[u] = a * sign * half[u];
                point[v] = b * half[v];
                point
            };
            let [a, b, c, d] = [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ];
            triangles.extend([[a, b, c], [a, c, d]]);
        }
    }
    let mut mesh = get_triangle_mesh(&triangles);
    mesh.triangle_faces = (0..12).map(|index| index / 2).collect();
    mesh.edge_ids = (0..mesh.edges.len() as u32).collect();
    mesh
}

//==================================================================================================
// Function Name: draw
//   Description: Draw a mesh on the processor into a square picture.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn draw(mesh: &Mesh3D, camera: &Camera, highlights: &Highlights) -> Vec<[u8; 3]> {
    get_model_image(mesh, camera, COLORS, 1.0, (SIDE, SIDE), true, highlights)
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&[r, g, b, _]| [r, g, b])
        .collect()
}

//==================================================================================================
// Function Name: get_place
//   Description: Get the normalized place of a point on the screen.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_place(camera: &Camera, point: [f32; 3]) -> (f64, f64) {
    let clip = transform(&get_view_projection(camera, 1.0), point);
    (f64::from(clip[0] / clip[3]), f64::from(clip[1] / clip[3]))
}

//==================================================================================================
// Function Name: at
//   Description: Get the pixel at a normalized place of a picture.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn at(picture: &[[u8; 3]], place: (f64, f64)) -> [u8; 3] {
    let side = SIDE as f64;
    let column = ((0.5 + 0.5 * place.0) * side) as usize;
    let row = ((0.5 - 0.5 * place.1) * side) as usize;
    picture[row.min(SIDE - 1) * SIDE + column.min(SIDE - 1)]
}

//==================================================================================================
// Function Name: get_display
//   Description: Describe a view drawn by one of the two renderers.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_display(backend: RenderBackend) -> ModelDisplay {
    ModelDisplay {
        backend,
        background: COLORS.background,
        line_thickness: 1,
        resolution: 2 * SIDE as u32,
        scale_factor: 1.0,
    }
}

//==================================================================================================
// Function Name: get_view
//   Description: Show a model view that reports what the mouse does.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_view(view: &ModelView, pick: bool) -> Element<'_, ViewportEvent> {
    view.get_view(
        |event| event,
        ViewParts {
            pick,
            ..ViewParts::default()
        },
    )
}

//==================================================================================================
// Function Name: send
//   Description: Send events to a view with the mouse at a place for each and collect the messages.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn send(view: &ModelView, pick: bool, events: &[(Point, Event)]) -> Vec<ViewportEvent> {
    let mut window = Window::open(Some("tiny-skia")).expect("the renderer on the processor");
    let mut messages = Vec::new();
    for (point, event) in events {
        let size = Size::new(SIDE as f32, SIDE as f32);
        let cache = std::mem::take(&mut window.cache);
        let content = get_view(view, pick);
        let mut shown = UserInterface::build(content, size, cache, &mut window.renderer);
        let _ = shown.update(
            std::slice::from_ref(event),
            mouse::Cursor::Available(*point),
            &mut window.renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        window.cache = shown.into_cache();
    }
    messages
}

// Declare a Window without a Screen with the Renderer of a Name====================================
struct Window {
    // Define the Renderer without a Screen=========================================================
    renderer: iced::Renderer,

    // Define the State Kept between Frames=========================================================
    cache: Cache,
}

impl Window {
    //==============================================================================================
    // Function Name: open
    //   Description: Open the window or give none when the computer has no such renderer.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn open(backend: Option<&str>) -> Option<Self> {
        let renderer = iced_test::futures::futures::executor::block_on(
            <iced::Renderer as Headless>::new(fonts::REGULAR, 16.into(), backend),
        )?;
        Some(Self {
            renderer,
            cache: Cache::new(),
        })
    }

    //==============================================================================================
    // Function Name: photograph
    //   Description: Draw a view and read the pixels of the window.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn photograph(&mut self, content: Element<'_, ViewportEvent>) -> Vec<u8> {
        let side = SIDE as f32;
        let cache = std::mem::take(&mut self.cache);
        let size = Size::new(side, side);
        let mut shown = UserInterface::build(content, size, cache, &mut self.renderer);
        let style = renderer::Style {
            text_color: Color::BLACK,
        };
        let mouse = mouse::Cursor::Unavailable;
        shown.draw(&mut self.renderer, &Theme::Light, &style, mouse);
        self.cache = shown.into_cache();
        let size = Size::new(2 * SIDE as u32, 2 * SIDE as u32);
        self.renderer.screenshot(size, 2.0, Color::WHITE)
    }
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn loose_triangles_become_a_smooth_mesh() {
    // Give a Box Three Normals at Every Corner and a Line at Every Edge============================
    let mesh = get_box([1.0, 2.0, 3.0]);
    assert_eq!((mesh.positions.len(), mesh.triangles.len()), (24, 12));
    assert_eq!((mesh.edges.len(), mesh.silhouettes.len()), (12, 0));
    assert_eq!(mesh.bounds, ([-1.0, -2.0, -3.0], [1.0, 2.0, 3.0]));
    for (position, normal) in mesh.positions.iter().zip(&mesh.normals) {
        let axis = normal.iter().position(|x| x.abs() > 0.99).expect("an axis");
        assert!(
            position[axis] * normal[axis] > 0.0,
            "a normal points outward"
        );
    }

    // Round the Side of a Drum Whose Only Sharp Lines Are Its Two Rims=============================
    let steps = 48;
    let at = |index: usize, z: f64| {
        let (sin, cos) = (TAU * (index % steps) as f64 / steps as f64).sin_cos();
        [cos, sin, z]
    };
    let mut drum = Vec::new();
    for index in 0..steps {
        let (a, b) = (at(index, 0.0), at(index + 1, 0.0));
        let (c, d) = (at(index + 1, 1.0), at(index, 1.0));
        drum.extend([[a, b, c], [a, c, d]]);
        drum.extend([[b, a, [0.0; 3]], [d, c, [0.0, 0.0, 1.0]]]);
    }
    let sound = get_triangle_mesh(&drum);
    assert_eq!(sound.edges.len(), 2 * steps);
    assert_eq!(sound.silhouettes.len(), steps);
    let is_round = |(p, n): (&[f32; 3], &[f32; 3])| {
        n[2].abs() > 0.99 || (p[0] * n[0] + p[1] * n[1] > 0.999 && n[2].abs() < 0.001)
    };
    assert!(sound.positions.iter().zip(&sound.normals).all(is_round));

    // Leave Out the Triangles without an Area or without a Usable Number===========================
    drum.push([[0.0; 3], [0.0; 3], [1.0; 3]]);
    drum.push([[0.0; 3], [f64::NAN, 0.0, 0.0], [1.0; 3]]);
    drum.push([[0.0; 3], [f64::INFINITY, 0.0, 0.0], [1.0; 3]]);
    assert_eq!(get_triangle_mesh(&drum).triangles, sound.triangles);
}

#[test]
fn camera_follows_the_mouse() {
    let mesh = get_box([1.0, 2.0, 3.0]);
    let fitted = get_fitted_camera(mesh.bounds);
    let is_inside = |camera: &Camera| {
        mesh.positions.iter().all(|&point| {
            let (x, y) = get_place(camera, point);
            x.abs() < 1.0 && y.abs() < 1.0
        })
    };
    assert!(is_inside(&fitted));

    // Turn the Camera Freely While the Model Stays in View and the Frame Stays Square==============
    let mut camera = fitted;
    for step in 0..200 {
        orbit(&mut camera, 13.0, if step % 3 == 0 { -40.0 } else { 17.0 });
        assert!(is_inside(&camera));
        let (r, u, f) = get_axes(&camera);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        for (value, wanted) in [(dot(r, u), 0.0), (dot(u, f), 0.0), (dot(f, f), 1.0)] {
            assert!((value - wanted).abs() < 1.0e-9);
        }
    }

    // Drag to the Right and See the Near Side of the Model Move to the Right=======================
    let (_, _, forward) = get_axes(&fitted);
    let near = forward.map(|value| -value as f32);
    let before = get_place(&fitted, near);
    let mut turned = fitted;
    orbit(&mut turned, 10.0, 0.0);
    assert!(get_place(&turned, near).0 > before.0 + 0.01);
    let mut turned = fitted;
    orbit(&mut turned, 0.0, 10.0);
    assert!(get_place(&turned, near).1 < before.1 - 0.01);

    // Pan the Target by Exactly the Pixels of the Drag=============================================
    let mut moved = fitted;
    pan(&mut moved, 30.0, 12.0, SIDE as f64);
    let (x, y) = get_place(&moved, [0.0; 3]);
    let half = 0.5 * SIDE as f64;
    assert!((x * half - 30.0).abs() < 0.01 && (y * half + 12.0).abs() < 0.01);

    // Zoom In on the Cursor So the Point under It Stays There======================================
    let (right, up, _) = get_axes(&fitted);
    let point = [0, 1, 2].map(|k| (0.7 * right[k] - 0.4 * up[k]) as f32);
    let cursor = get_place(&fitted, point);
    let mut near = fitted;
    zoom(&mut near, 3.0, cursor, 1.0);
    let after = get_place(&near, point);
    assert!(near.distance < 0.8 * fitted.distance);
    assert!((after.0 - cursor.0).abs() < 1.0e-4 && (after.1 - cursor.1).abs() < 1.0e-4);
    zoom(&mut near, 1.0e6, cursor, 1.0);
    assert!(near.distance >= 0.29 * fitted.radius);
}

#[test]
fn picture_shows_what_the_mouse_picks() {
    let mesh = get_box([1.0, 2.0, 3.0]);
    let highlights = Highlights {
        faces: (0..6)
            .map(|face| (face, FACE_COLORS[face as usize]))
            .collect(),
        ..Highlights::default()
    };
    let mut camera = get_fitted_camera(mesh.bounds);
    let mut seen = [0; 6];
    for turn in 0..6 {
        orbit(&mut camera, 130.0, if turn == 3 { 150.0 } else { -90.0 });
        let picture = draw(&mesh, &camera, &highlights);
        let places = (0..900).map(|k| [k % 30, k / 30].map(|k| f64::from(k) / 15.0 - 0.967));
        for [x, y] in places {
            let picked = pick_face(&mesh, &camera, (x, y), VIEWPORT);
            let shown = at(&picture, (x, y));
            if shown == COLORS.background {
                assert_eq!(picked, None);
                continue;
            }

            // Compare the Hue of the Pixel with the Tint of the Face Away from the Lines===========
            let hue = |color: [f64; 3]| {
                let peak = color.iter().copied().fold(1.0, f64::max);
                color.map(|channel| channel / peak)
            };
            let shown = hue(shown.map(f64::from));
            let is_like = |face: usize| {
                let tint = hue([0, 1, 2].map(|k| {
                    let (body, tint) = (COLORS.body[k], FACE_COLORS[face][k]);
                    0.3 * f64::from(body) + 0.7 * f64::from(tint)
                }));
                (0..3).all(|k| (shown[k] - tint[k]).abs() < 0.05)
            };
            if let Some(face) = (0..6).find(|&face| is_like(face)) {
                let is_flat = [-0.02, 0.02]
                    .iter()
                    .all(|&d| pick_face(&mesh, &camera, (x + d, y + d), VIEWPORT) == picked);
                if is_flat {
                    assert_eq!(picked, Some(face as u32));
                    seen[face] += 1;
                }
            }
        }
    }
    assert!(seen.iter().all(|&count| count > 100), "{seen:?}");
}

#[test]
fn lines_and_points_are_picked_on_the_near_side() {
    let half = [1.0, 2.0, 3.0];
    let mesh = get_box(half);
    let camera = get_fitted_camera(mesh.bounds);
    let (_, _, forward) = get_axes(&camera);
    let mut hidden = 0;
    for (ends, &id) in mesh.edges.iter().zip(&mesh.edge_ids) {
        let [a, b] = ends.map(|end| mesh.positions[end as usize]);
        let middle = [0, 1, 2].map(|k| 0.5 * (a[k] + b[k]));
        let place = get_place(&camera, middle);

        // Hide a Line Whose Two Sides Both Look Away from the Eye==================================
        let is_hidden = (0..3)
            .filter(|&k| middle[k].abs() > 0.01)
            .all(|k| f64::from(middle[k]) * forward[k] > 0.0);
        let picked = pick_edge(&mesh, &camera, place, VIEWPORT);
        if is_hidden {
            assert_ne!(picked, Some(id));
            hidden += 1;
        } else {
            assert_eq!(picked, Some(id));
        }
    }
    assert_eq!(hidden, 3);
    assert_eq!(pick_edge(&mesh, &camera, (0.95, 0.95), VIEWPORT), None);

    // Find the Point of the Surface under the Mouse================================================
    let point = [0.3, -0.5, 3.0_f32];
    let (face, found) =
        pick_point(&mesh, &camera, get_place(&camera, point), VIEWPORT).expect("a point");
    assert_eq!(face, 5);
    assert!((0..3).all(|k| (found[k] - f64::from(point[k])).abs() < 1.0e-4));
    assert_eq!(pick_point(&mesh, &camera, (0.95, 0.95), VIEWPORT), None);
}

#[test]
fn colors_lines_and_solids_are_drawn() {
    let mut mesh = get_box([1.0; 3]);
    let camera = get_fitted_camera(mesh.bounds);
    let plain = draw(&mesh, &camera, &Highlights::default());
    assert_eq!(at(&plain, (0.95, 0.95)), COLORS.background);

    // Color One Line and Find Its Color Only on It=================================================
    let is_red = |color: &[u8; 3]| color[0] > 200 && color[1] < 60 && color[2] < 60;
    let marked = |id: u32| {
        let highlights = Highlights {
            edges: vec![(id, [255, 0, 0])],
            ..Highlights::default()
        };
        let picture = draw(&mesh, &camera, &highlights);
        picture.iter().filter(|color| is_red(color)).count()
    };
    let counts: Vec<usize> = mesh.edge_ids.iter().map(|&id| marked(id)).collect();
    assert_eq!(counts.iter().filter(|&&count| count > 50).count(), 9);
    assert_eq!(counts.iter().filter(|&&count| count < 20).count(), 3);
    assert_eq!(marked(99), 0);

    // Hide a Solid inside the Model and Show It beside the Model===================================
    let solid = |shift: f64| {
        let small = get_box([0.3; 3]);
        Highlights {
            solids: Arc::new(Solids {
                positions: small
                    .positions
                    .iter()
                    .map(|p| [p[0], p[1], p[2] + shift as f32])
                    .collect(),
                normals: small.normals,
                colors: vec![[255, 0, 0]; small.triangles.len()],
                triangles: small.triangles,
            }),
            ..Highlights::default()
        }
    };
    assert_eq!(draw(&mesh, &camera, &solid(0.0)), plain);
    let picture = draw(&mesh, &camera, &solid(1.3));
    let is_solid = |color: &&[u8; 3]| color[0] > 80 && color[1] < 10 && color[2] < 10;
    assert!(picture.iter().filter(is_solid).count() > 300);

    // Draw the Colors of the Corners When the Mesh Has Them========================================
    mesh.colors = vec![[0.0, 1.0, 0.0]; mesh.positions.len()];
    let colored = draw(&mesh, &camera, &Highlights::default());
    let middle = at(&colored, (0.0, 0.0));
    assert!(
        middle[1] > 180 && middle[0] == 0 && middle[2] == 0,
        "{middle:?}"
    );
}

#[test]
fn both_renderers_draw_the_same() {
    // Skip the Comparison on a Computer without a Graphics Card====================================
    let Some(mut window) = Window::open(Some("wgpu")) else {
        return;
    };
    let mut boxed = get_box([1.0; 3]);
    boxed.colors = boxed
        .positions
        .iter()
        .map(|p| p.map(|x| 0.5 + 0.4 * x))
        .collect();
    let small = get_box([0.004, 0.004, 0.02]);
    let highlights = Highlights {
        faces: vec![(TOP_FACE, [255, 150, 40]), (5, [90, 190, 210])],
        edges: vec![(TOP_FACE, [220, 30, 30])],
        solids: Arc::new(Solids {
            positions: small.positions,
            normals: small.normals,
            colors: vec![[40, 160, 90]; small.triangles.len()],
            triangles: small.triangles,
        }),
    };
    for (object, mesh) in [get_gear(GearShape::default()), boxed]
        .into_iter()
        .enumerate()
    {
        let mesh = Arc::new(mesh);
        let mut pictures = [RenderBackend::Cpu, RenderBackend::Gpu].map(|backend| {
            let mut view = ModelView::default();
            view.set_highlights(highlights.clone());
            view.show(object as u32, &mesh, get_display(backend));
            window.photograph(get_view(&view, false))
        });
        let [cpu, gpu] = &mut pictures;
        let blank = cpu
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[0] == 255 && p[1] == 255)
            .count();
        assert!(
            blank < 9 * cpu.len() / 40,
            "the model fills part of the view"
        );
        let gaps: Vec<u8> = cpu.iter().zip(&*gpu).map(|(a, b)| a.abs_diff(*b)).collect();
        let far = gaps.iter().filter(|&&gap| gap > 24).count();
        assert!(
            100 * far < 2 * gaps.len(),
            "{far} of {} values differ",
            gaps.len()
        );
        let sum: u64 = gaps.iter().map(|&gap| u64::from(gap)).sum();
        assert!(sum < 2 * gaps.len() as u64, "the mean gap is {sum}");
    }
}

#[test]
fn mouse_turns_moves_zooms_and_picks() {
    let mut view = ModelView::default();
    view.show(
        0,
        &Arc::new(get_gear(GearShape::default())),
        get_display(RenderBackend::Cpu),
    );
    let button = |button, is_down| {
        Event::Mouse(if is_down {
            mouse::Event::ButtonPressed(button)
        } else {
            mouse::Event::ButtonReleased(button)
        })
    };
    let moved = |position| Event::Mouse(mouse::Event::CursorMoved { position });
    let (start, end) = (Point::new(120.0, 120.0), Point::new(150.0, 110.0));
    let drag = |held| {
        [
            (start, button(held, true)),
            (end, moved(end)),
            (end, button(held, false)),
        ]
    };
    let get_drag = |pan| ViewportEvent::Dragged {
        dx: 30.0,
        dy: -10.0,
        pan,
        height: 240.0,
    };

    // Turn with the Left Button and Move with the Others or with Shift=============================
    for (held, pan) in [
        (Button::Left, false),
        (Button::Right, true),
        (Button::Middle, true),
    ] {
        let wanted = [get_drag(pan), ViewportEvent::DragEnded];
        assert_eq!(send(&view, false, &drag(held)), wanted);
        assert_eq!(send(&view, true, &drag(held)), wanted);
    }
    let shift = keyboard::Event::ModifiersChanged(Modifiers::SHIFT);
    let mut events = vec![(start, Event::Keyboard(shift))];
    events.extend(drag(Button::Left));
    assert_eq!(send(&view, false, &events)[0], get_drag(true));

    // Take a Press without a Move as a Click Only When Picking=====================================
    let still = [
        (start, button(Button::Left, true)),
        (start, button(Button::Left, false)),
    ];
    let click = ViewportEvent::Clicked {
        x: 0.0,
        y: 0.0,
        aspect: 1.0,
        height: 240.0,
    };
    assert_eq!(send(&view, true, &still), [click]);

    // Forgive a Hand That Moves the Mouse a Little While It Clicks=================================
    let near = Point::new(122.0, 121.0);
    let shaky = [
        (start, button(Button::Left, true)),
        (near, moved(near)),
        (near, button(Button::Left, false)),
    ];
    assert_eq!(send(&view, true, &shaky), [click]);
    assert_eq!(send(&view, false, &still), [ViewportEvent::DragEnded]);
    let corner = Point::new(180.0, 60.0);
    let hover = ViewportEvent::Hovered {
        x: 0.5,
        y: 0.5,
        aspect: 1.0,
        height: 240.0,
    };
    assert_eq!(send(&view, true, &[(corner, moved(corner))]), [hover]);
    assert!(send(&view, false, &[(corner, moved(corner))]).is_empty());

    // Count Forty Pixels of a Trackpad as One Step of a Wheel======================================
    for delta in [
        ScrollDelta::Lines { x: 0.0, y: 2.0 },
        ScrollDelta::Pixels { x: 0.0, y: 80.0 },
    ] {
        let wheel = Event::Mouse(mouse::Event::WheelScrolled { delta });
        let wanted = ViewportEvent::Zoomed {
            steps: 2.0,
            x: 0.5,
            y: 0.5,
            aspect: 1.0,
        };
        assert_eq!(send(&view, false, &[(corner, wheel)]), [wanted]);
    }
}

#[test]
fn a_view_shows_only_the_wanted_parts() {
    let Some(mut window) = Window::open(None) else {
        return;
    };
    let mut view = ModelView::default();
    let mesh = Arc::new(get_empty_mesh());
    view.show(0, &mesh, get_display(RenderBackend::Cpu));
    let mut photograph = |parts: ViewParts<'static, ViewportEvent>| {
        window.photograph(view.get_view(|event| event, parts))
    };

    // Leave Everything Out by Default==============================================================
    let alone = photograph(ViewParts::default());
    assert!(alone.iter().all(|value| *value == 255), "the view is empty");

    // Show Each Part in Its Own Place Given as the Quarter of the View=============================
    let title = ViewParts {
        title: String::from("Title"),
        ..ViewParts::default()
    };
    let fit = ViewParts {
        on_fit: Some(ViewportEvent::DragEnded),
        ..ViewParts::default()
    };
    let help = ViewParts {
        has_help: true,
        ..ViewParts::default()
    };
    let axes = ViewParts {
        has_axes: true,
        ..ViewParts::default()
    };
    let left = ViewParts {
        left: Some(iced::widget::text("A").into()),
        ..ViewParts::default()
    };
    for (name, parts, quarters) in [
        ("title", title, [true, true, false, false]),
        ("fit", fit, [false, false, false, true]),
        ("help", help, [true, false, false, false]),
        ("axes", axes, [false, false, true, false]),
        ("left", left, [true, false, false, false]),
    ] {
        let picture = photograph(parts);
        let mut found = [false; 4];
        for (index, pixel) in picture.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (index % (2 * SIDE), index / (2 * SIDE));
            if *pixel != [255; 4] {
                found[usize::from(x >= SIDE) + 2 * usize::from(y >= SIDE)] = true;
            }
        }
        assert_eq!(found, quarters, "{name}");
    }

    // Tell the Controls Alone from the Controls beside the Help Icon===============================
    let [alone, both] = [false, true].map(|has_help| {
        photograph(ViewParts {
            has_help,
            left: Some(iced::widget::text("A").into()),
            ..ViewParts::default()
        })
    });
    assert_ne!(alone, both, "the help icon needs to be asked for");
}

#[test]
fn view_is_kept_for_the_same_object_only() {
    let display = get_display(RenderBackend::Cpu);
    let look = |view: &ModelView| {
        let (_, point) = view.pick_point((0.0, 0.2), VIEWPORT).expect("the model");
        point.map(|value| (value * 1.0e6).round())
    };
    let mut view = ModelView::default();
    view.show(0, &Arc::new(get_box([1.0; 3])), display);
    let fitted = look(&view);
    view.update(ViewportEvent::Dragged {
        dx: 60.0,
        dy: 25.0,
        pan: false,
        height: 240.0,
    });
    let turned = look(&view);
    assert_ne!(turned, fitted);

    // Keep the View When the Object Changes a Little and Fit It to Another Object==================
    view.show(0, &Arc::new(get_box([1.0; 3])), display);
    assert_eq!(look(&view), turned);
    view.show(1, &Arc::new(get_box([1.0; 3])), display);
    assert_eq!(look(&view), fitted);

    // Fit the View on Demand=======================================================================
    view.update(ViewportEvent::Zoomed {
        steps: 2.0,
        x: 0.4,
        y: 0.4,
        aspect: 1.0,
    });
    assert_ne!(look(&view), fitted);
    view.fit();
    assert_eq!(look(&view), fitted);

    // Shift the Model to the Left Half of the View=================================================
    view.set_view_shift(-0.5);
    view.fit();
    assert!(view.pick_face((-0.5, 0.0), VIEWPORT).is_some());
    assert!(view.pick_face((0.5, 0.0), VIEWPORT).is_none());
    assert!((0..100).any(|k| {
        view.pick_edge((-0.01 * f64::from(k), 0.0), VIEWPORT)
            .is_some()
    }));
}

#[test]
fn page_colors_the_face_under_the_mouse() {
    let mut page = ModelPage::default();
    page.sync(&Theme::Light);
    let (x, y, aspect, height) = (0.0, -0.12, 1.0, 700.0);
    let hover = ViewportEvent::Hovered {
        x,
        y,
        aspect,
        height,
    };
    page.update(ModelMessage::ViewportChanged(hover));
    assert_eq!((page.hover, page.picked.len()), (Some(TOP_FACE), 0));
    let click = || {
        ModelMessage::ViewportChanged(ViewportEvent::Clicked {
            x,
            y,
            aspect,
            height,
        })
    };
    page.update(click());
    assert_eq!(page.picked, [TOP_FACE]);
    page.update(click());
    assert!(page.picked.is_empty());
    page.update(ModelMessage::KindSelected(ModelKind::Wave));
    page.sync(&Theme::Dark);
    let _ = page.view();
}

#[test]
fn broken_models_do_not_stop_the_program() {
    // Point Every List outside the Mesh and Fill It with Numbers That Are Not Usable===============
    let mut broken = get_box([1.0; 3]);
    broken.triangles.push([0, 1, 900]);
    broken.triangle_faces.push(7);
    broken.edges.push([0, 900]);
    broken.silhouettes.push(SilhouetteEdge {
        ends: [900, 0],
        normals: [[0.0; 3]; 2],
    });
    broken.positions[0] = [f32::NAN, 0.0, 0.0];
    broken.positions[5] = [f32::INFINITY, 0.0, 0.0];
    let mut short = get_box([1.0; 3]);
    short.normals.truncate(3);
    short.colors = vec![[1.0; 3]; 2];
    let mut endless = get_box([1.0; 3]);
    endless.bounds = ([f32::NEG_INFINITY; 3], [f32::NAN; 3]);
    let highlights = Highlights {
        solids: Arc::new(Solids {
            positions: vec![[0.0; 3]; 2],
            normals: Vec::new(),
            triangles: vec![[0, 1, 2]],
            colors: vec![[0; 3]],
        }),
        ..Highlights::default()
    };
    let mut windows: Vec<Window> = [Some("tiny-skia"), Some("wgpu")]
        .into_iter()
        .filter_map(Window::open)
        .collect();
    for mesh in [broken, short, endless, get_empty_mesh()] {
        let camera = get_fitted_camera(mesh.bounds);
        assert!(camera.distance.is_finite());
        let _ = draw(&mesh, &camera, &highlights);
        let sizes = [(0, 0), (1, 1), (3, 200)];
        for size in sizes {
            let image = get_model_image(&mesh, &camera, COLORS, 0.0, size, true, &highlights);
            assert_eq!(image.len(), 4 * size.0.max(1) * size.1.max(1));
        }
        let _ = pick_edge(&mesh, &camera, (0.0, 0.0), VIEWPORT);
        let mesh = Arc::new(mesh);
        for (window, backend) in windows
            .iter_mut()
            .zip([RenderBackend::Cpu, RenderBackend::Gpu])
        {
            let mut view = ModelView::default();
            view.set_highlights(highlights.clone());
            view.show(0, &mesh, get_display(backend));
            let _ = window.photograph(get_view(&view, true));
        }
    }

    // Move a Camera without a Usable Size==========================================================
    let mut camera = get_fitted_camera(([0.0; 3], [1.0; 3]));
    camera.radius = f64::NAN;
    zoom(&mut camera, 1.0, (0.0, 0.0), 1.0);

    // Leave Out a Triangle Whose Corners Are Missing and Measure Only Usable Points================
    let mut mesh = get_empty_mesh();
    push_triangle(&mut mesh, [0, 1, 2], 0);
    assert!(mesh.triangles.is_empty());
    mesh.positions = vec![[f32::NAN; 3], [1.0; 3], [-1.0; 3]];
    set_bounds(&mut mesh);
    assert_eq!(mesh.bounds, ([-1.0; 3], [1.0; 3]));
}

#[test]
fn renderer_follows_the_graphics() {
    let choose = |backend, adapter, forced| get_render_backend(backend, adapter, forced);
    for backend in ["Metal", "Vulkan", "Dx12", "Gl"] {
        assert_eq!(choose(backend, "Real Card", None), RenderBackend::Gpu);
    }
    for (backend, adapter) in [
        ("tiny-skia", "Real Card"),
        ("Vulkan", "llvmpipe (LLVM 15.0.7, 256 bits)"),
        ("Dx12", "Microsoft Basic Render Driver"),
        ("", ""),
    ] {
        assert_eq!(choose(backend, adapter, None), RenderBackend::Cpu);
        assert_eq!(choose(backend, adapter, Some("GPU")), RenderBackend::Gpu);
    }
    assert_eq!(
        choose("Metal", "Real Card", Some("cpu")),
        RenderBackend::Cpu
    );
}
