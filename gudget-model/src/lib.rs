//! Interactive 3D models for programs built on Iced.
//!
//! A [`Mesh3D`] holds triangles, lines and the numbers of its faces and edges, and a [`ModelView`]
//! shows it. The same picture comes from the graphics card or, where there is none, from the
//! processor. Faces and lines can be highlighted and picked with the mouse.
//!
//! [`Mesh3D`]: mesh::Mesh3D
//! [`ModelView`]: model_view::ModelView

/// The camera that looks at a model.
pub mod camera;
/// Colors for single faces and lines, and arrows or other solids beside a model.
pub mod highlight;
/// The model, made of triangles and lines.
pub mod mesh;
mod model_gpu;
/// The view of a model, which turns, moves and zooms with the mouse.
pub mod model_view;
/// The search for the face or the line under the mouse.
pub mod pick;
/// The software renderer for a computer without a graphics card.
pub mod rasterizer;
/// The choice between the graphics card and the processor.
pub mod render_backend;
/// A model made from loose triangles.
pub mod triangle_mesh;
mod vector;
/// The layer that takes the mouse and shows the axes.
pub mod viewport;
