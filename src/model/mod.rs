//! Interactive GPU and CPU 3D mesh viewer with picking and highlighting for Gudget and Iced.
//!
//! A [`Mesh3D`] holds triangles, lines and the numbers of its faces and edges, and a [`ModelView`]
//! shows it. The same picture comes from the graphics card or, where there is none, from the
//! processor. Faces and lines can be highlighted and picked with the mouse:
//!
//! ```no_run
//! use std::sync::Arc;
//! use gudget::model::mesh::Mesh3D;
//! use gudget::model::model_view::{ModelDisplay, ModelView, ViewParts};
//! use gudget::model::render_backend::RenderBackend;
//! use gudget::model::viewport::ViewportEvent;
//!
//! #[derive(Clone)]
//! enum Message {
//!     Turned(ViewportEvent),
//!     Fit,
//! }
//!
//! fn show_mesh<'a>(view: &'a mut ModelView, mesh: &Arc<Mesh3D>) -> iced::Element<'a, Message> {
//!     view.show(
//!         0,
//!         mesh,
//!         ModelDisplay {
//!             backend: RenderBackend::Cpu,
//!             background: [255, 255, 255],
//!             line_thickness: 1,
//!             resolution: 800,
//!             scale_factor: 1.0,
//!         },
//!     );
//!     view.get_view(
//!         Message::Turned,
//!         ViewParts {
//!             title: String::from("Part"),
//!             on_fit: Some(Message::Fit),
//!             has_help: true,
//!             ..ViewParts::default()
//!         },
//!     )
//! }
//! ```
//!
//! [`Mesh3D`]: crate::model::mesh::Mesh3D
//! [`ModelView`]: crate::model::model_view::ModelView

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
