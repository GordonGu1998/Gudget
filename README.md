<h1 align="center">Gudget</h1>

<p align="center"><b>Widgets, plots and 3D views for desktop programs in Rust.</b><br>Built on <a href="https://github.com/iced-rs/iced">Iced</a> 0.14, in a light and a dark theme.</p>

<p align="center"><a href="#highlights">Highlights</a> · <a href="#widgets">Widgets</a> · <a href="#install">Install</a> · <a href="#first-window">First Window</a> · <a href="#examples">Examples</a></p>

<p align="center"><img src="assets/readme/program.png" width="820" alt="A gear designer in the light and the dark theme"></p>

## Highlights

<table>
<tr>
<td width="419">
<b>2D Heatmap</b><br>Any <code>ndarray</code> table with axes, units and a labeled colorbar.<br><br>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/heatmap-dark.png">
<img src="assets/readme/heatmap-light.png" width="392" alt="2D Heatmap">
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
<b>1D Plot</b><br>Lines with a legend, linear or logarithmic axes, and the values under the mouse.<br><br>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/line-plot-dark.png">
<img src="assets/readme/line-plot-light.png" width="392" alt="1D Plot">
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
<b>3D View</b><br>Turn, move and zoom a mesh, click its faces, color it by values.<br><br>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/gear-dark.gif">
<img src="assets/readme/gear-light.gif" width="392" alt="3D View">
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
<b>Forms with Units</b><br>Labels, boxes and units line up by themselves.<br><br>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/form-dark.png">
<img src="assets/readme/form-light.png" width="392" alt="Forms with Units">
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
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/buttons-dark.png">
<img src="assets/readme/buttons-light.png" width="246" alt="Buttons">
</picture>
<br><a href="gudget-gallery/src/examples/button.rs">Buttons</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/choices-dark.png">
<img src="assets/readme/choices-light.png" width="246" alt="Choices">
</picture>
<br><a href="gudget-gallery/src/examples/selection.rs">Choices</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/slider-dark.png">
<img src="assets/readme/slider-light.png" width="246" alt="Slider and Stepper">
</picture>
<br><a href="gudget-gallery/src/examples/slider.rs">Slider and Stepper</a></td>
</tr>
<tr>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/text-input-dark.png">
<img src="assets/readme/text-input-light.png" width="246" alt="Text Input">
</picture>
<br><a href="gudget-gallery/src/examples/text_input.rs">Text Input</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/date-dark.png">
<img src="assets/readme/date-light.png" width="246" alt="Date Picker">
</picture>
<br><a href="gudget-gallery/src/examples/date.rs">Date Picker</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/color-dark.png">
<img src="assets/readme/color-light.png" width="246" alt="Color Picker">
</picture>
<br><a href="gudget-gallery/src/examples/color.rs">Color Picker</a></td>
</tr>
<tr>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/menu-dark.png">
<img src="assets/readme/menu-light.png" width="246" alt="Menu Bar">
</picture>
<br><a href="gudget-gallery/src/examples/menu.rs">Menu Bar</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/table-dark.png">
<img src="assets/readme/table-light.png" width="246" alt="Table">
</picture>
<br><a href="gudget-gallery/src/examples/table.rs">Table</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/dialog-dark.png">
<img src="assets/readme/dialog-light.png" width="246" alt="Dialogs">
</picture>
<br><a href="gudget-gallery/src/examples/dialog.rs">Dialogs</a></td>
</tr>
<tr>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/tiles-dark.png">
<img src="assets/readme/tiles-light.png" width="246" alt="Tiles">
</picture>
<br><a href="gudget-gallery/src/examples/tiles.rs">Tiles</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/progress-dark.png">
<img src="assets/readme/progress-light.png" width="246" alt="Progress Bar">
</picture>
<br><a href="gudget-gallery/src/examples/progress.rs">Progress Bar</a></td>
<td align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/readme/messages-dark.png">
<img src="assets/readme/messages-light.png" width="246" alt="Messages and Help">
</picture>
<br><a href="gudget-gallery/src/examples/message.rs">Messages and Help</a></td>
</tr>
</table>

More in the gallery: dropdown with search, navigation bars, cards, scatter plot and heatmap of categories.

## Install

```toml
[dependencies]
iced = "0.14"
gudget = { git = "https://github.com/GordonGu1998/Gudget" }

# Only for plots
gudget-plot = { git = "https://github.com/GordonGu1998/Gudget" }

# Only for 3D views
gudget-model = { git = "https://github.com/GordonGu1998/Gudget" }
```

## First Window

A widget is a function. It takes the values to show and the message to send, and returns an Iced
element, so it mixes freely with the widgets of Iced.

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

The gallery shows every widget beside the code that draws it, ready to copy:

```bash
cargo run
```

Small programs to start from:

| Command | Shows |
|---|---|
| `cargo run --example first_window` | A card with a button |
| `cargo run --example form` | Text boxes, a unit, a dropdown and a slider |
| `cargo run --example heatmap` | A 2D heatmap with its colorbar and the values under the mouse |
| `cargo run --example line_plot` | A 1D plot with two lines |
| `cargo run --example gear` | A 3D view of a gear |

<details>
<summary><b>All modules</b></summary>

## Modules

**`gudget`**

| Module | Content |
|---|---|
| `button` | Main, quiet and on/off buttons, reset, undo and show/hide |
| `choice` | Radio buttons and switches |
| `form` | Rows with a label: text box with a unit, stepper, dropdown, search, sliders, checkbox, text of several lines |
| `entry` | Reading and checking the number of a text box |
| `date`, `color` | Date picker and color picker |
| `table` | Numbered rows to edit, add and delete |
| `card`, `tile` | Cards with a title and actions, large tiles to choose from |
| `bar`, `menu` | Navigation bars at the bottom, the top and the side, menu bar |
| `page` | Joins the bars and the page into a window |
| `dialog`, `progress` | Questions and running operations over the window, progress bar |
| `help` | Tooltips, information icons, warnings |
| `pill`, `overlay` | Switches, small menus and legends over a plot |
| `theme`, `style`, `sizes`, `fonts` | Light and dark theme with a blue or purple accent, styles, sizes, and the typeface Inter with the icons |

**`gudget-plot`**

| Module | Content |
|---|---|
| `heatmap`, `category_heatmap` | Heatmap of an `ndarray` table, of values or of named categories |
| `line_plot`, `scatter_plot` | Lines with a legend and markers, named dots on logarithmic axes |
| `colormap`, `colorbar` | Viridis, Plasma, Inferno and Jet, and a colorbar for any view |
| `chart` | Titles, axes and labels for charts of your own |
| `axis` | Linear and logarithmic scales |
| `chart_view`, `reading` | Shows a plot with the values under the mouse, or reads them for your own view |
| `allocated_image` | Shows a picture without flicker |

A plot is an image. Draw it when its data change, keep the chart or the handle, and show it in `view`.

**`gudget-model`**

| Module | Content |
|---|---|
| `model_view` | The 3D view. Title, axes, Fit button, help and picking are optional |
| `mesh`, `triangle_mesh` | Triangles with faces and colors, also from loose triangles as in an STL file |
| `highlight`, `pick` | Colors of single faces and edges, and what is under the mouse |
| `render_backend` | Draws on the graphics card, or on the processor where there is none |

</details>

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. The typeface Inter, which every
program with Gudget embeds, stays under the [SIL Open Font License](assets/fonts/Inter/OFL.txt).

A contribution submitted for inclusion is licensed under both licenses, without additional terms.
