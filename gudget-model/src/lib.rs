//! Interactive 3D models for programs built on Iced.
//!
//! A [`Mesh3D`] holds triangles, lines and the numbers of its faces and edges, and a [`ModelView`]
//! shows it. The same picture comes from the graphics card or, where there is none, from the
//! processor. Faces and lines can be highlighted and picked with the mouse.
//!
//! [`Mesh3D`]: mesh::Mesh3D
//! [`ModelView`]: model_view::ModelView

pub mod camera;
pub mod highlight;
pub mod mesh;
mod model_gpu;
pub mod model_view;
pub mod pick;
pub mod rasterizer;
pub mod render_backend;
pub mod triangle_mesh;
mod vector;
pub mod viewport;
