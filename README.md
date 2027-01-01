<p align="center"><img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/icon/Gudget_256.png" width="96" alt="Gudget icon"></p>

<h1 align="center">Gudget</h1>

<p align="center"><b>Widgets, plots, and 3D views for desktop programs in Rust.</b><br>Built on <a href="https://github.com/iced-rs/iced">Iced</a> 0.14 with cohesive light and dark themes.</p>

<p align="center">
  <a href="https://crates.io/crates/gudget"><img src="https://img.shields.io/crates/v/gudget?style=flat-square&color=2563EB" alt="crates.io"></a>
  <a href="https://docs.rs/gudget"><img src="https://img.shields.io/docsrs/gudget?style=flat-square" alt="docs.rs"></a>
  <a href="https://github.com/GordonGu1998/Gudget/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/GordonGu1998/Gudget/ci.yml?branch=main&style=flat-square&label=CI" alt="CI status"></a>
  <img src="https://img.shields.io/badge/Iced-0.14-2563EB?style=flat-square" alt="Iced 0.14">
  <img src="https://img.shields.io/badge/Rust-2024-1C1D21?style=flat-square" alt="Rust 2024">
  <img src="https://img.shields.io/badge/unsafe-forbid-16A34A?style=flat-square" alt="unsafe forbid">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-6B7280?style=flat-square" alt="MIT or Apache-2.0 license"></a>
</p>

<p align="center"><a href="#highlights">Highlights</a> · <a href="#widgets">Widgets</a> · <a href="#install">Install</a> · <a href="#first-window">First Window</a> · <a href="#examples">Examples</a></p>

<p align="center"><img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/program.png" width="820" alt="A gear designer in the light and the dark theme"></p>

<p align="justify"><b>Gudget</b> is a unified desktop UI toolkit for Rust built on <a href="https://github.com/iced-rs/iced">Iced</a>, designed for applications, especially technical, scientific, and engineering tools, that demand a cohesive, precision interface without assembling a design system from scratch. While crates like <code>iced_aw</code> provide useful standalone widgets, they leave visual consistency, form alignment, input confirmation, adaptive layouts, and visualization to each app, often forcing developers to stitch together mismatched widget, plotting, and 3D libraries. Gudget closes those gaps with one intentional, opinionated design language featuring light and dark themes, blue or purple accents, embedded Inter typography, and Lucide icons. It covers window layouts, menu bars, unit-aware forms with live numeric feedback, pickers, tables, and dialogs, alongside optional Cargo features for interactive 2D heatmaps and 1D plots (<code>plot</code>) and GPU/CPU 3D mesh views (<code>model</code>). Every widget is a plain function returning a standard Iced <code>Element</code>, so you enable only the features you need and compose them freely with stock Iced widgets.</p>

- **Opinionated, verified look:** Fixed design tokens with contrast-checked light and dark themes (≥ 4.5:1), blue or purple accents, embedded Inter typography, and Lucide icons. Built for visual consistency rather than per-widget color overrides.
- **Precision desktop ergonomics:** Auto-aligned unit forms, live numeric input confirmation (pending, confirmed, and rejected states), Enter/Tab/Escape keyboard handling, viewport-aware popovers, and adaptive layouts that stay intact down to compact windows (`960 × 640`).
- **Integrated 2D plots & 3D views:** Optional `plot` (`gudget::plot`) and `model` (`gudget::model`) features share the same theme and typeface, adding live cursor readouts, colorbars, face/edge picking, and GPU rendering with CPU software fallback.
- **Safe & modular:** `#![forbid(unsafe_code)]`, panic-free library code (`unwrap`, `expect`, and `panic!` denied), and plain function widgets that mix seamlessly with stock Iced.

## Highlights

<table>
<tr>
<td width="419">
<b>2D Heatmap</b><br>Any <code>ndarray</code> table with labeled axes, units, and a matching colorbar.<br><br>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/heatmap-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/heatmap-light.png" width="392" alt="2D Heatmap">
</picture>
</td>
<td width="419">

```rust,ignore
let chart = get_heatmap_chart(
    &waves,
    HeatmapSpec {
        z_factor: 1.0,
        colormap: ColorMap::Viridis,
        include: None,
    },
    PlotWindow {
        x_range: 0.0..10.0,
        y_range: 0.0..10.0,
    },
    AxisLabels {
        x_label: "X [mm]",
        y_label: "Y [mm]",
    },
    Some("Height [mm]"),
    ChartStyle::new(theme, "Waves", 800),
);
ChartView::new(&chart).into()
```

</td>
</tr>
<tr>
<td width="419">
<b>1D Plot</b><br>Multi-series line plots with legends, linear or log axes, and live cursor readouts.<br><br>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/line-plot-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/line-plot-light.png" width="392" alt="1D Plot">
</picture>
</td>
<td width="419">

```rust,ignore
let lines = [
    Line::new("Low", &x, &low),
    Line::new("Medium", &x, &medium),
    Line::new("High", &x, &high),
];
let chart = get_lines_chart(
    LinesSpec {
        lines: &lines,
        ..LinesSpec::default()
    },
    AxisLabels {
        x_label: "Time [s]",
        y_label: "Height [mm]",
    },
    ChartStyle::new(
        theme, "Damping", 800,
    ),
);
ChartView::new(&chart).into()
```

</td>
</tr>
<tr>
<td width="419">
<b>3D View</b><br>Orbit, pan, and zoom a 3D mesh, pick faces or edges, and color by scalar values on GPU or CPU.<br><br>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/gear-dark.gif">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/gear-light.gif" width="392" alt="3D View">
</picture>
</td>
<td width="419">

```rust,ignore
self.model.show(
    0,
    &self.gear,
    ModelDisplay {
        backend: RenderBackend::Cpu,
        background,
        line_thickness: 1,
        resolution: 1200,
        scale_factor: 1.0,
    },
);
self.model.get_view(
    Message::Turned,
    ViewParts {
        title: String::from("Gear"),
        on_fit: Some(Message::Fit),
        has_help: true,
        ..ViewParts::default()
    },
)
```

</td>
</tr>
<tr>
<td width="419">
<b>Forms with Units</b><br>Aligned labels, inputs, and unit selectors with live validation and amber pending, green confirmed, and red rejected feedback.<br><br>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/form-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/form-light.png" width="392" alt="Forms with Units">
</picture>
</td>
<td width="419">

```rust,ignore
let length = get_float_group_unit(
    FieldText {
        label: "Length:",
        hint: "Float",
        value: &self.length,
    },
    Message::Length,
    Message::LengthDone,
    UnitChoice {
        options: &["mm", "in"][..],
        selected: Some(self.unit),
        on_selected: Message::Unit,
    },
);
let metal = get_dropdown_group(
    "Metal:",
    &["Steel", "Bronze"][..],
    Some(self.metal),
    Message::Metal,
);
```

</td>
</tr>
</table>

## Widgets

Click a name to see its full code.

<table>
<tr>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/buttons-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/buttons-light.png" width="246" alt="Buttons">
</picture>
<br><a href="gudget-gallery/src/examples/button.rs">Buttons</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/choices-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/choices-light.png" width="246" alt="Choices">
</picture>
<br><a href="gudget-gallery/src/examples/selection.rs">Choices</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/slider-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/slider-light.png" width="246" alt="Slider and Stepper">
</picture>
<br><a href="gudget-gallery/src/examples/slider.rs">Slider and Stepper</a></td>
</tr>
<tr>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/text-input-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/text-input-light.png" width="246" alt="Text Input">
</picture>
<br><a href="gudget-gallery/src/examples/text_input.rs">Text Input</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/date-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/date-light.png" width="246" alt="Date Picker">
</picture>
<br><a href="gudget-gallery/src/examples/date.rs">Date Picker</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/color-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/color-light.png" width="246" alt="Color Picker">
</picture>
<br><a href="gudget-gallery/src/examples/color.rs">Color Picker</a></td>
</tr>
<tr>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/menu-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/menu-light.png" width="246" alt="Menu Bar">
</picture>
<br><a href="gudget-gallery/src/examples/menu.rs">Menu Bar</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/table-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/table-light.png" width="246" alt="Table">
</picture>
<br><a href="gudget-gallery/src/examples/table.rs">Table</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/dialog-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/dialog-light.png" width="246" alt="Dialogs">
</picture>
<br><a href="gudget-gallery/src/examples/dialog.rs">Dialogs</a></td>
</tr>
<tr>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/tiles-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/tiles-light.png" width="246" alt="Tiles">
</picture>
<br><a href="gudget-gallery/src/examples/tiles.rs">Tiles</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/progress-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/progress-light.png" width="246" alt="Progress Bar">
</picture>
<br><a href="gudget-gallery/src/examples/progress.rs">Progress Bar</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/messages-dark.png">
<img src="https://raw.githubusercontent.com/GordonGu1998/Gudget/main/assets/readme/messages-light.png" width="246" alt="Messages and Help">
</picture>
<br><a href="gudget-gallery/src/examples/message.rs">Messages and Help</a></td>
</tr>
</table>

Also included in the interactive gallery: searchable dropdowns, navigation bars, cards, scatter plots, and categorical heatmaps. Clone the repo and run `cargo run` to explore every widget beside its copyable source code.

## Install

Add `gudget` once and enable optional features only for what your application uses:

| Feature | Enables |
|---|---|
| *(default)* | Themes, embedded Inter font, Lucide icons, window layouts, forms, pickers, tables, menus, and dialogs |
| `plot` | `gudget::plot`, with 2D heatmaps, 1D line and scatter plots, colorbars, and live cursor readouts |
| `model` | `gudget::model`, with an interactive GPU/CPU 3D mesh viewer, face/edge picking, and highlighting (enables `plot`) |
| `full` | All optional features (`plot` and `model`) |

```toml
[dependencies]
iced = "0.14"

# Core widgets only
gudget = "0.1"

# With 2D plots and 3D views
# gudget = { version = "0.1", features = ["plot", "model"] }
```

> **Note:** When using the `plot` feature, call `gudget::plot::backend::register_plot_fonts()` once at startup so plot titles and axes render in Inter.

## First Window

Every widget is a plain function: pass the state to display and the messages to emit, and it returns
a standard Iced `Element` that composes freely with stock Iced widgets.

```rust,no_run
use gudget::button::get_primary_button;
use gudget::card::get_card;
use gudget::{fonts, theme};
use iced::widget::{center, column, text};
use iced::{Element, theme::Mode};

#[derive(Default)]
struct App {
    count: u32,
}

#[derive(Debug, Clone)]
enum Message {
    AddPressed,
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::AddPressed => self.count += 1,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let count = text(format!("Pressed: {}", self.count));
        let button = get_primary_button("Add", Some(Message::AddPressed));
        center(get_card("Counter", column![count, button].spacing(10).into())).into()
    }
}

fn main() -> iced::Result {
    let app = iced::application(App::default, App::update, App::view)
        .default_font(fonts::REGULAR)
        .theme(|_: &App| theme::ThemeOption::Light.resolve(Mode::None))
        .style(|_: &App, theme| theme::get_window_style(theme));
    fonts::BYTES
        .iter()
        .fold(app, |app, bytes| app.font(*bytes))
        .run()
}
```

## Examples

Run the interactive gallery to explore every widget beside the code that draws it, ready to copy:

```bash
git clone https://github.com/GordonGu1998/Gudget
cd Gudget
cargo run
```

Focused starter examples:

| Command | Source | Shows |
|---|---|---|
| `cargo run --example first_window` | <a href="gudget-gallery/examples/first_window.rs">first_window.rs</a> | A card with a button |
| `cargo run --example form` | <a href="gudget-gallery/examples/form.rs">form.rs</a> | Validated inputs, a unit selector, a dropdown, and a slider |
| `cargo run --example heatmap` | <a href="gudget-gallery/examples/heatmap.rs">heatmap.rs</a> | A 2D heatmap with a colorbar and live cursor readouts |
| `cargo run --example line_plot` | <a href="gudget-gallery/examples/line_plot.rs">line_plot.rs</a> | A multi-series 1D line plot |
| `cargo run --example gear` | <a href="gudget-gallery/examples/gear.rs">gear.rs</a> | An interactive 3D gear view |

<details>
<summary><b>All modules</b></summary>

## Modules

**`gudget`**

| Module | Content |
|---|---|
| `button` | Primary, quiet, and toggle buttons, plus reset, undo, and visibility controls |
| `choice` | Radio groups and switches |
| `form` | Aligned rows with labels, unit inputs, steppers, dropdowns, search, sliders, checkboxes, and multi-line text areas |
| `entry` | Parsing, formatting, and validating numeric inputs |
| `date`, `color` | Popover calendar date picker and HSV/hex color picker |
| `table` | Editable numbered tables with add and delete controls |
| `card`, `tile` | Titled cards with header actions and selectable option tiles |
| `bar`, `menu` | Top, side, and bottom navigation bars and in-window menu bars |
| `page` | Window frames, adaptive split rows, and focus confirmation |
| `dialog`, `progress` | Modal confirmation and progress dialogs over a dimmed backdrop, plus progress bars |
| `help` | Tooltips, info icons, and inline status messages |
| `pill`, `overlay` | Floating controls, corner menus, notes, and legends over plots |
| `theme`, `style`, `sizes`, `fonts` | Light and dark themes with blue or purple accents, shared styles, layout sizes, embedded Inter fonts, and Lucide icons |

**`gudget::plot`** *(feature `plot`)*

| Module | Content |
|---|---|
| `heatmap`, `category_heatmap` | Numerical and categorical heatmaps from `ndarray` tables |
| `line_plot`, `scatter_plot` | Multi-series line plots with legends and markers, plus log-scale scatter plots |
| `colormap`, `colorbar` | Viridis, Plasma, Inferno, and Jet colormaps, plus standalone colorbars |
| `chart`, `backend` | Shared titles, axes, labels, and font registration for custom plots |
| `axis` | Linear and logarithmic scales |
| `chart_view`, `reading` | Interactive plot view with live cursor readouts and hit queries |
| `allocated_image` | Flicker-free cached image widget |

Plots render to cached image handles when data change, so `view` displays them with zero per-frame redraw cost.

**`gudget::model`** *(feature `model`)*

| Module | Content |
|---|---|
| `model_view` | Interactive 3D viewport with optional title, axes, Fit button, help tooltip, and picking |
| `mesh`, `triangle_mesh` | Indexed face/edge meshes and conversion from loose triangles such as STL files |
| `highlight`, `pick` | Per-face and per-edge highlighting and cursor hit testing |
| `render_backend` | Hardware GPU rendering with automatic CPU software fallback |

</details>

## License

[MIT](https://github.com/GordonGu1998/Gudget/blob/main/LICENSE-MIT) or [Apache 2.0](https://github.com/GordonGu1998/Gudget/blob/main/LICENSE-APACHE), at your option. The typeface Inter, which every
program with Gudget embeds, stays under the [SIL Open Font License](https://github.com/GordonGu1998/Gudget/blob/main/assets/fonts/Inter/OFL.txt).

A contribution submitted for inclusion is licensed under both licenses, without additional terms.
