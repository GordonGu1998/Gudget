# Gudget

Widgets, plots and 3D views for desktop programs in Rust, built on
[Iced](https://github.com/iced-rs/iced) 0.14, with one look in a light and a dark theme.

- **Widgets:** buttons, forms with units, dropdowns with search, sliders, tables, date and color
  pickers, cards, dialogs, menus and navigation bars
- **Plots:** 2D heatmaps with a labeled colorbar, 1D plots, scatter plots and heatmaps of categories
- **3D view:** turn, move and zoom a mesh, click its faces, color it by values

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
| `cargo run --example heatmap` | A 2D heatmap with its colorbar |
| `cargo run --example line_plot` | A 1D plot |
| `cargo run --example gear` | A 3D view of a gear |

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
| `theme`, `style`, `sizes`, `fonts` | Colors, styles, sizes, and the typeface Inter with the icons |

**`gudget-plot`**

| Module | Content |
|---|---|
| `heatmap`, `category_heatmap` | Heatmap of an `ndarray` table, of values or of named categories |
| `line_plot`, `scatter_plot` | Line with markers, named dots on logarithmic axes |
| `colormap`, `colorbar` | Viridis, Plasma, Inferno and Jet, and a colorbar for any view |
| `chart` | Titles, axes and labels for charts of your own |
| `allocated_image` | Shows a plot without flicker |

A plot is an image. Draw it when its data change, keep the handle, and show it in `view`.

**`gudget-model`**

| Module | Content |
|---|---|
| `model_view` | The 3D view. Title, axes, Fit button, help and picking are optional |
| `mesh`, `triangle_mesh` | Triangles with faces and colors, also from loose triangles as in an STL file |
| `highlight`, `pick` | Colors of single faces and edges, and what is under the mouse |
| `render_backend` | Draws on the graphics card, or on the processor where there is none |

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. The typeface Inter, which every
program with Gudget embeds, stays under the [SIL Open Font License](assets/fonts/Inter/OFL.txt).

A contribution submitted for inclusion is licensed under both licenses, without additional terms.
