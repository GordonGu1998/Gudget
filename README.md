# Gudget

Theme, page layout and widgets shared by engineering programs built on
[Iced](https://github.com/iced-rs/iced) 0.14. The name joins Gu and widget.

A widget takes only texts, numbers, choices and colors, and returns the message of the caller. The
library never knows what a program computes, so no solver or model belongs here.

## What It Holds

| Module | Content |
|---|---|
| `theme`, `fonts`, `sizes`, `style` | Light and dark theme, Inter and the icons, shared sizes, styles of the controls |
| `bar` | Navigation bar at the bottom, top bar, sidebar |
| `page` | Frame of the window, form beside a plot, centered cards, one small card |
| `card` | Titled cards with actions and an information icon, plot cards, scrolling column of cards, card over a dimmed window |
| `form` | Rows with a label: text box with a unit, stepper, dropdown, slider, read-only value, checkbox |
| `button` | Primary, quiet, toggle, card header, delete, reset, undo, eye switch |
| `table` | Numbered rows with a delete button each and Add below |
| `dialog` | Messages answered by a click, Enter or Escape, and the progress of an operation with its stages |
| `menu` | Menu bar in the window with shortcuts, dividers and dimmed items |
| `help`, `pill`, `tile` | Tooltips and messages, floating plot controls and chips, tiles |
| `overlay` | Placement of a control over a corner of a plot |
| `entry` | Reading and writing the number of a text box |

The plots are in the crate `gudget-plot`, so a program without plots does not carry them:

| Module | Content |
|---|---|
| `heatmap`, `category_heatmap` | Heatmap of a table with a colorbar, of named categories, and of one category graded by its values |
| `line_plot`, `scatter_plot` | Line with markers, named dots on log axes with lines of constant ratio |
| `colormap` | Inferno, Plasma and Viridis from the original tables, and Jet |
| `chart`, `label`, `backend` | Titles, axes, fonts and labels for charts of your own, drawn with [plotters](https://github.com/plotters-rs/plotters) |
| `colorbar`, `note`, `allocated_image` | Colorbar over another view, notes on a picture, an image without flicker |

A plot is drawn once when its data change. A value that is not a number leaves its cell empty, and a
plot that cannot be drawn becomes an empty image. The colorbar, the legend and the title of a
heatmap can be left out.

The 3D view is in the crate `gudget-model`:

| Module | Content |
|---|---|
| `model_view` | A model to turn, move and zoom with the mouse. Title, Fit button, help icon, axes, picking and further controls are optional |
| `mesh`, `triangle_mesh` | Triangles with faces, edges and colors, also from loose triangles as in an STL file |
| `highlight` | Colors of single faces and edges, solids drawn with the model such as arrows |
| `pick` | Face, edge or point under the mouse |
| `camera`, `viewport` | Camera and mouse, for views of your own |
| `rasterizer`, `render_backend` | Drawing on the processor when the computer has no graphics card, and the choice between the two |

## Use

The example at the top of `src/lib.rs` sets the theme and the fonts. A page is then built from the
bars and cards:

```rust
get_frame(Frame { menu_bar: None, top_bar, side_bar, page, nav_bar })
```

The gallery shows the widgets in both themes. It computes nothing.

```bash
cargo run
```

## Check

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Rust is pinned in `rust-toolchain.toml`.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT License](LICENSE-MIT), at your option.

The typeface Inter in `assets/fonts/Inter` is not modified and stays under the
[SIL Open Font License 1.1](assets/fonts/Inter/OFL.txt). It is embedded in every program that uses
Gudget, so such a program carries that notice too.

Unless you state otherwise, any contribution you submit for inclusion in this work, as defined in the
Apache-2.0 license, is licensed under both licenses as above, without additional terms.
