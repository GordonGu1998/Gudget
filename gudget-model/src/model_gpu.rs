//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Standard Library======================================================
use std::sync::Arc;

// Import Components from the Iced Library with Its Access to the Graphics Card=====================
use iced::wgpu;
use iced::widget::shader::{self, Pipeline, Primitive, Viewport};
use iced::{Rectangle, mouse};

// Import the Camera the Light and the Lines Shared with the Renderer on the Processor==============
use crate::camera::{
    Camera, Mat4, get_eye, get_line_depth_bias, get_view_axes, get_view_projection,
};
use crate::rasterizer::{
    COLOR_SHADE_SHARE, EMPHASIS_WIDTH, FILL_DIRECTION, KEY_DIRECTION, LIGHT_AMBIENT, LIGHT_FILL,
    LIGHT_KEY, LIGHT_SKY, TINT_SHARE, get_clip_lines,
};

// Import the Model and Its Colors==================================================================
use crate::highlight::{Highlights, ModelColors};
use crate::mesh::Mesh3D;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Shaders of the Model and of the Copy into the Window==================================
const MODEL_SHADER: &str = include_str!("model.wgsl");
const BLIT_SHADER: &str = include_str!("model_blit.wgsl");

// Define the Format of the Offscreen Image Colors and Depth========================================
const OFFSCREEN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

// Define How Many Times the Offscreen Image Is Larger Than the Window Which Is Averaged Down=======
const OFFSCREEN_SCALE: u32 = 2;

// Define the Size in Bytes of the Data of the Scene of a Corner of the Mesh and of a Line==========
const SCENE_BYTES: u64 = 176;
const CORNER_BYTES: u64 = 40;
const LINE_BYTES: u64 = 48;

// Define the Attributes of a Corner Position Normal Tint and of a Line Two Ends Color==============
const TRIANGLE_ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4];
const LINE_ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];

//==================================================================================================
// State
//==================================================================================================
// Declare the Model and the Camera and the Colors and the Line Width===============================
#[derive(Debug, Clone)]
pub struct ModelScene {
    // Define the Model to Draw=====================================================================
    pub mesh: Arc<Mesh3D>,

    // Define the Camera That Looks at It===========================================================
    pub camera: Camera,

    // Define the Colors of the Model===============================================================
    pub colors: ModelColors,

    // Define the Width of the Lines in Pixels======================================================
    pub line_width: f32,

    // Define the Faces Edges and Solids in Other Colors============================================
    pub highlights: Highlights,
}

// Declare the Oversized Offscreen Image of the Model with Its Depth and Window Copy================
struct Target {
    // Define the Size in Pixels====================================================================
    size: (u32, u32),

    // Define the Picture before Its Pixels Are Averaged============================================
    color: wgpu::Texture,

    // Define the Distance of Every Pixel to the Camera=============================================
    depth: wgpu::TextureView,

    // Define the Picture as the Input of the Copy==================================================
    copy_group: wgpu::BindGroup,
}

// Declare What the Graphics Card Keeps for the Model===============================================
pub struct ModelPipeline {
    // Define the Pipelines of the Triangles the Lines and the Copy into the Window=================
    triangle_pipeline: wgpu::RenderPipeline,

    // Define the Steps That Draw the Lines=========================================================
    line_pipeline: wgpu::RenderPipeline,

    // Define the Steps That Copy the Picture to the Window=========================================
    copy_pipeline: wgpu::RenderPipeline,

    // Define the Scene Data and the Layout and the Sampler and the Copy Flag=======================
    scene_buffer: wgpu::Buffer,

    // Define the Inputs of the Scene===============================================================
    scene_group: wgpu::BindGroup,

    // Define the Layout of the Inputs of the Copy==================================================
    copy_layout: wgpu::BindGroupLayout,

    // Define the Reader of the Picture=============================================================
    copy_sampler: wgpu::Sampler,

    // Define the Color Format of the Window========================================================
    copy_flags: wgpu::Buffer,

    // Define the Mesh and Line Buffers with Their Lines Count and Capacity=========================
    mesh_key: Option<(u64, Highlights)>,

    // Define the Corners of the Triangles by Part==================================================
    corners: Vec<(wgpu::Buffer, u32)>,

    // Define the Corners of the Lines==============================================================
    lines: Option<wgpu::Buffer>,

    // Define the Bytes Reserved for the Lines======================================================
    line_capacity: u64,

    // Define the Number of Lines===================================================================
    line_count: u32,

    // Define the Offscreen Image and What It Was Drawn with========================================
    target: Option<Target>,

    // Define the Values Drawn Last=================================================================
    last_key: Option<RenderKey>,
}

// Declare What the Offscreen Image Was Last Drawn with to Draw It Again Only When It Differs=======
#[derive(Debug, Clone, PartialEq)]
struct RenderKey {
    // Define the Version of the Model==============================================================
    mesh_version: u64,

    // Define the Faces Edges and Solids in Other Colors============================================
    highlights: Highlights,

    // Define the Camera That Looks at the Model====================================================
    camera: Camera,

    // Define the Colors of the Model===============================================================
    colors: ModelColors,

    // Define the Bits of the Line Width============================================================
    line_width: u32,

    // Define the Size in Pixels====================================================================
    size: (u32, u32),
}

// Declare the Primitive the Window Draws Which Is the Scene========================================
#[derive(Debug)]
pub struct ModelPrimitive(ModelScene);

//==================================================================================================
// Implementation
//==================================================================================================
impl ModelPipeline {
    //==============================================================================================
    // Function Name: create
    //   Description: Create the pipelines of the model and of the copy into the window.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub fn create(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let (scene_layout, scene_buffer, scene_group) = create_scene_group(device);
        let (triangle_pipeline, line_pipeline) = create_model_pipelines(device, &scene_layout);
        let (copy_pipeline, copy_layout, copy_sampler, copy_flags) = create_copy(device, format);
        Self {
            triangle_pipeline,
            line_pipeline,
            copy_pipeline,
            scene_buffer,
            scene_group,
            copy_layout,
            copy_sampler,
            copy_flags,
            mesh_key: None,
            corners: Vec::new(),
            lines: None,
            line_capacity: 0,
            line_count: 0,
            target: None,
            last_key: None,
        }
    }

    //==============================================================================================
    // Function Name: render
    //   Description: Draw the scene into the offscreen image of a given size.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scene: &ModelScene,
        size: (u32, u32),
    ) {
        let limit = device.limits().max_texture_dimension_2d;
        let size = (size.0.clamp(1, limit), size.1.clamp(1, limit));
        let key = RenderKey {
            mesh_version: scene.mesh.version,
            highlights: scene.highlights.clone(),
            camera: scene.camera,
            colors: scene.colors,
            line_width: scene.line_width.to_bits(),
            size,
        };
        if self.last_key.as_ref() == Some(&key) {
            return;
        }
        self.update_target(device, size);
        self.update_mesh(device, queue, &scene.mesh, &scene.highlights);
        let matrix = get_view_projection(&scene.camera, f64::from(size.0) / f64::from(size.1));
        let eye = get_eye(&scene.camera).map(|value| value as f32);
        self.write_scene(queue, scene, (&matrix, eye), size);
        self.write_lines(device, queue, scene, (&matrix, eye));
        self.draw_offscreen(device, queue, scene.colors.background);
        self.last_key = Some(key);
    }

    //==============================================================================================
    // Function Name: write_scene
    //   Description: Write the matrix eye colors and line width to the buffer of the scene.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn write_scene(
        &self,
        queue: &wgpu::Queue,
        scene: &ModelScene,
        view: (&Mat4, [f32; 3]),
        size: (u32, u32),
    ) {
        let (matrix, eye) = view;
        let color = |rgb: [u8; 3]| [0, 1, 2].map(|k| f32::from(rgb[k]) / 255.0);
        let mut values: Vec<f32> = matrix.iter().flatten().copied().collect();
        values.extend([eye[0], eye[1], eye[2], 0.0]);
        values.extend(color(scene.colors.body));
        values.push(1.0);
        values.extend(color(scene.colors.line));
        values.push(1.0);
        let half_width = 0.5 * scene.line_width.max(1.0) * OFFSCREEN_SCALE as f32;
        values.extend([
            half_width,
            size.0 as f32,
            size.1 as f32,
            get_line_depth_bias(&scene.camera, f64::from(size.1)),
        ]);
        for axis in get_view_axes(&scene.camera) {
            values.extend([axis[0], axis[1], axis[2], 0.0]);
        }
        let bytes: Vec<u8> = values
            .iter()
            .flat_map(|value| value.to_ne_bytes())
            .collect();
        queue.write_buffer(&self.scene_buffer, 0, &bytes);
    }

    //==============================================================================================
    // Function Name: write_lines
    //   Description: Write the eye dependent lines of the model to the buffer of the lines.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn write_lines(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scene: &ModelScene,
        view: (&Mat4, [f32; 3]),
    ) {
        let (matrix, eye) = view;
        let mut lines = get_clip_lines(&scene.mesh, matrix, eye, &scene.highlights);

        // Keep the Lines That Fit in the Largest Buffer of the Graphics Card=======================
        let limit = device.limits().max_buffer_size;
        lines.truncate((limit / LINE_BYTES) as usize);
        self.line_count = lines.len() as u32;
        if !lines.is_empty() {
            let needed = lines.len() as u64 * LINE_BYTES;
            if self.lines.is_none() || self.line_capacity < needed {
                self.line_capacity = needed.next_power_of_two().min(limit);
                self.lines = Some(device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("gudget model lines"),
                    size: self.line_capacity,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
            }
            // Write Each Line as Two Ends and a Color Whose Last Value Is a Width Factor===========
            let bytes: Vec<u8> = lines
                .iter()
                .flat_map(|line| {
                    let color = match line.color {
                        Some(rgb) => [
                            f32::from(rgb[0]) / 255.0,
                            f32::from(rgb[1]) / 255.0,
                            f32::from(rgb[2]) / 255.0,
                            EMPHASIS_WIDTH,
                        ],
                        None => [0.0; 4],
                    };
                    line.start.into_iter().chain(line.end).chain(color)
                })
                .flat_map(|value| value.to_ne_bytes())
                .collect();
            if let Some(buffer) = &self.lines {
                queue.write_buffer(buffer, 0, &bytes);
            }
        }
    }

    //==============================================================================================
    // Function Name: draw_offscreen
    //   Description: Draw the triangles and then the lines into the offscreen image.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw_offscreen(&self, device: &wgpu::Device, queue: &wgpu::Queue, background: [u8; 3]) {
        let Some(target) = &self.target else {
            return;
        };
        let view = target
            .color
            .create_view(&wgpu::TextureViewDescriptor::default());
        let channel = |value: u8| f64::from(value) / 255.0;
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("gudget model encoder"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("gudget model pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: channel(background[0]),
                            g: channel(background[1]),
                            b: channel(background[2]),
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            for (corners, count) in &self.corners {
                pass.set_pipeline(&self.triangle_pipeline);
                pass.set_bind_group(0, &self.scene_group, &[]);
                pass.set_vertex_buffer(0, corners.slice(..));
                pass.draw(0..*count, 0..1);
            }
            if let Some(lines) = &self.lines
                && self.line_count > 0
            {
                pass.set_pipeline(&self.line_pipeline);
                pass.set_bind_group(0, &self.scene_group, &[]);
                pass.set_vertex_buffer(0, lines.slice(..));
                pass.draw(0..6, 0..self.line_count);
            }
        }
        queue.submit([encoder.finish()]);
    }

    //==============================================================================================
    // Function Name: copy_into
    //   Description: Copy the offscreen image into the pass of the window over its whole viewport.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn copy_into(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(target) = &self.target {
            pass.set_pipeline(&self.copy_pipeline);
            pass.set_bind_group(0, &target.copy_group, &[]);
            pass.draw(0..3, 0..1);
        }
    }

    //==============================================================================================
    // Function Name: update_target
    //   Description: Make the offscreen image with its depth and the copy group.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn update_target(&mut self, device: &wgpu::Device, size: (u32, u32)) {
        if self
            .target
            .as_ref()
            .is_some_and(|target| target.size == size)
        {
            return;
        }
        let extent = wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        };
        let color = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gudget model image"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: OFFSCREEN_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let depth = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("gudget model depth"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let view = color.create_view(&wgpu::TextureViewDescriptor::default());
        let copy_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("gudget model copy group"),
            layout: &self.copy_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.copy_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.copy_flags.as_entire_binding(),
                },
            ],
        });
        self.target = Some(Target {
            size,
            color,
            depth,
            copy_group,
        });
    }

    //==============================================================================================
    // Function Name: update_mesh
    //   Description: Upload the triangles of the mesh when the buffer holds other ones.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn update_mesh(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mesh: &Mesh3D,
        highlights: &Highlights,
    ) {
        let key = (mesh.version, highlights.clone());
        if self.mesh_key.as_ref() == Some(&key) {
            return;
        }
        self.mesh_key = Some(key);
        let corners = get_corner_values(mesh, highlights);

        // Split a Large Model into Buffers the Graphics Card Accepts with Whole Triangles in Each==
        let per_buffer = device.limits().max_buffer_size / (3 * CORNER_BYTES) * 3;
        self.corners = corners
            .chunks((per_buffer as usize).max(3))
            .map(|chunk| {
                let bytes: Vec<u8> = chunk
                    .iter()
                    .flatten()
                    .flat_map(|value| value.to_ne_bytes())
                    .collect();
                let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("gudget model corners"),
                    size: bytes.len() as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                queue.write_buffer(&buffer, 0, &bytes);
                (buffer, chunk.len() as u32)
            })
            .collect();
    }
}

//==================================================================================================
// Function Name: get_corner_values
//   Description: List the position the normal and the tint of the corners of every triangle.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_corner_values(mesh: &Mesh3D, highlights: &Highlights) -> Vec<[f32; 10]> {
    let share = |rgb: [u8; 3]| rgb.map(|channel| f32::from(channel) / 255.0);
    let solids = &highlights.solids;
    let count = 3 * (mesh.triangles.len() + solids.triangles.len());
    let mut values: Vec<[f32; 10]> = Vec::with_capacity(count);

    // Add a Triangle Only When All of Its Corners Are in the Mesh==================================
    let mut add = |corners: [Option<[f32; 10]>; 3]| {
        if let [Some(a), Some(b), Some(c)] = corners {
            values.extend([a, b, c]);
        }
    };
    let join = |p: [f32; 3], n: [f32; 3], [r, g, b]: [f32; 3], mark: f32| {
        [p[0], p[1], p[2], n[0], n[1], n[2], r, g, b, mark]
    };
    for (triangle, &face) in mesh.triangles.iter().zip(&mesh.triangle_faces) {
        let (tint, mark) = match highlights.face(face) {
            Some(rgb) => (share(rgb), TINT_SHARE),
            None => ([0.0; 3], 0.0),
        };
        add(triangle.map(|corner| {
            let corner = corner as usize;
            let (&position, &normal) = (mesh.positions.get(corner)?, mesh.normals.get(corner)?);

            // Mark the Corner Color by a Share of Two for the Shader===============================
            Some(if mesh.colors.is_empty() {
                join(position, normal, tint, mark)
            } else {
                join(position, normal, *mesh.colors.get(corner)?, 2.0)
            })
        }));
    }

    // Add the Solids with a Tint Share of One So They Keep Their Own Color=========================
    for (triangle, &color) in solids.triangles.iter().zip(&solids.colors) {
        add(triangle.map(|corner| {
            let corner = corner as usize;
            let (&position, &normal) = (solids.positions.get(corner)?, solids.normals.get(corner)?);
            Some(join(position, normal, share(color), 1.0))
        }));
    }
    values
}

//==================================================================================================
// Function Name: create_scene_group
//   Description: Create the buffer of the scene data and its group.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn create_scene_group(
    device: &wgpu::Device,
) -> (wgpu::BindGroupLayout, wgpu::Buffer, wgpu::BindGroup) {
    // Define the Group of the Scene Read by Both Stages============================================
    let scene_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("gudget model scene layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let scene_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("gudget model scene"),
        size: SCENE_BYTES,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let scene_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("gudget model scene group"),
        layout: &scene_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: scene_buffer.as_entire_binding(),
        }],
    });
    (scene_layout, scene_buffer, scene_group)
}

//==================================================================================================
// Function Name: create_model_pipelines
//   Description: Create the triangle pipeline and the line pipeline of the model.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn create_model_pipelines(
    device: &wgpu::Device,
    scene_layout: &wgpu::BindGroupLayout,
) -> (wgpu::RenderPipeline, wgpu::RenderPipeline) {
    // Define the Shader of the Model with the Light of the Processor Renderer======================
    let vector = |v: [f32; 3]| format!("vec3<f32>({:?}, {:?}, {:?})", v[0], v[1], v[2]);
    let model_source = MODEL_SHADER
        .replace("LIGHT_AMBIENT", &format!("{LIGHT_AMBIENT:?}"))
        .replace("LIGHT_SKY", &format!("{LIGHT_SKY:?}"))
        .replace("LIGHT_KEY", &format!("{LIGHT_KEY:?}"))
        .replace("LIGHT_FILL", &format!("{LIGHT_FILL:?}"))
        .replace("COLOR_SHADE_SHARE", &format!("{COLOR_SHADE_SHARE:?}"))
        .replace("KEY_DIRECTION", &vector(KEY_DIRECTION))
        .replace("FILL_DIRECTION", &vector(FILL_DIRECTION));
    let model_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("gudget model shader"),
        source: wgpu::ShaderSource::Wgsl(model_source.into()),
    });

    let model_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("gudget model layout"),
        bind_group_layouts: &[scene_layout],
        push_constant_ranges: &[],
    });

    // Define the Pipeline of the Triangles Which Keep the Nearest and Cull the Back Faces==========
    let color_target = wgpu::ColorTargetState {
        format: OFFSCREEN_FORMAT,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    };
    let triangle_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("gudget model triangles"),
        layout: Some(&model_layout),
        vertex: wgpu::VertexState {
            module: &model_shader,
            entry_point: Some("vs_triangle"),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: CORNER_BYTES,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &TRIANGLE_ATTRIBUTES,
            }],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &model_shader,
            entry_point: Some("fs_triangle"),
            targets: &[Some(color_target.clone())],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: Some(wgpu::Face::Back),
            ..wgpu::PrimitiveState::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: true,
            depth_compare: wgpu::CompareFunction::Less,
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    });

    // Define the Pipeline of the Lines Which Test the Depth without Writing It=====================
    let line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("gudget model lines"),
        layout: Some(&model_layout),
        vertex: wgpu::VertexState {
            module: &model_shader,
            entry_point: Some("vs_line"),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: LINE_BYTES,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &LINE_ATTRIBUTES,
            }],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &model_shader,
            entry_point: Some("fs_line"),
            targets: &[Some(color_target)],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: false,
            depth_compare: wgpu::CompareFunction::LessEqual,
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    });

    (triangle_pipeline, line_pipeline)
}

//==================================================================================================
// Function Name: create_copy
//   Description: Create the pipeline copying the offscreen image into the window.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn create_copy(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
) -> (
    wgpu::RenderPipeline,
    wgpu::BindGroupLayout,
    wgpu::Sampler,
    wgpu::Buffer,
) {
    // Define the Copy of the Offscreen Image into the Pass of the Window===========================
    let copy_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("gudget model copy shader"),
        source: wgpu::ShaderSource::Wgsl(BLIT_SHADER.into()),
    });
    let copy_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("gudget model copy layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });
    let copy_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("gudget model copy pipeline layout"),
        bind_group_layouts: &[&copy_layout],
        push_constant_ranges: &[],
    });
    let copy_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("gudget model copy"),
        layout: Some(&copy_pipeline_layout),
        vertex: wgpu::VertexState {
            module: &copy_shader,
            entry_point: Some("vs_blit"),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &copy_shader,
            entry_point: Some("fs_blit"),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    });
    let copy_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("gudget model copy sampler"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..wgpu::SamplerDescriptor::default()
    });
    let copy_flags = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("gudget model copy flags"),
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: true,
    });
    let srgb = if format.is_srgb() { 1.0_f32 } else { 0.0 };
    let flags: Vec<u8> = [srgb, 0.0, 0.0, 0.0]
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect();
    copy_flags
        .slice(..)
        .get_mapped_range_mut()
        .copy_from_slice(&flags);
    copy_flags.unmap();

    (copy_pipeline, copy_layout, copy_sampler, copy_flags)
}

//==================================================================================================
// Widget Logic
//==================================================================================================
// Define the Iced Shader Pipeline of the Model Made Once at the First Draw=========================
impl Pipeline for ModelPipeline {
    //==============================================================================================
    // Function Name: new
    //   Description: Create the pipeline of the model for the device and format.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self::create(device, format)
    }
}

// Define the Primitive Drawing the Scene Offscreen Then Copying It into the Window Pass============
impl Primitive for ModelPrimitive {
    type Pipeline = ModelPipeline;

    //==============================================================================================
    // Function Name: prepare
    //   Description: Render the scene offscreen at the physical size of the window.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn prepare(
        &self,
        pipeline: &mut ModelPipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let scale = viewport.scale_factor();
        let side = |logical: f32| ((logical * scale).round() as u32).max(1) * OFFSCREEN_SCALE;
        pipeline.render(
            device,
            queue,
            &self.0,
            (side(bounds.width), side(bounds.height)),
        );
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Copy the offscreen image into the pass of the window.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw(&self, pipeline: &ModelPipeline, render_pass: &mut wgpu::RenderPass<'_>) -> bool {
        pipeline.copy_into(render_pass);
        true
    }
}

// Define the Shader Widget Showing the Scene Which Takes No Input the Layer over It Does===========
impl<Message> shader::Program<Message> for ModelScene {
    type State = ();
    type Primitive = ModelPrimitive;

    //==============================================================================================
    // Function Name: draw
    //   Description: Build the primitive that draws the scene.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw(&self, _state: &(), _cursor: mouse::Cursor, _bounds: Rectangle) -> ModelPrimitive {
        ModelPrimitive(self.clone())
    }
}
