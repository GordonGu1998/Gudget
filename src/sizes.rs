//==================================================================================================
// Constants
//==================================================================================================
// Define the Smallest Window in Which a Page Keeps Its Look========================================
/// Smallest window in which a form fits beside a plot.
///
/// Give it to `min_size` in the window settings of your program.
pub const MIN_WINDOW_SIZE: iced::Size = iced::Size::new(960.0, 640.0);

// Define the Height of the Navigation Bar at the Bottom============================================
/// Height of the bar at the bottom of the window.
pub const NAV_BAR_HEIGHT: f32 = 55.0;

// Define the Height of the Top Bar as Two Thirds of the Navigation Bar=============================
/// Height of the bar at the top of the window.
pub const TOP_BAR_HEIGHT: f32 = NAV_BAR_HEIGHT * 2.0 / 3.0;

// Define the Height of the Menu Bar above the Top Bar==============================================
/// Height of the menu bar.
pub const MENU_BAR_HEIGHT: f32 = 28.0;

// Define the Width Portions of the Sidebar and of the Page beside It===============================
/// Part of the width of the window for the sidebar.
pub const SIDEBAR_PORTION: u16 = 1;
// Define the Part of the Width of the Window for the Page beside the Sidebar-----------------------
/// Part of the width of the window for the page beside the sidebar.
pub const PAGE_PORTION: u16 = 13;

// Define the Padding around the Content of a Page with Cards=======================================
/// Padding around the content of a page.
pub const PAGE_PADDING: f32 = 15.0;

// Define the Narrowest Form beside a Plot Which Holds Its Longest Row==============================
/// Width a form keeps beside a plot.
///
/// In a small window it gives up its empty margins below this width, until its controls just fit.
pub const FORM_MIN_WIDTH: f32 = 560.0;

// Define the Narrowest Gap around the Form and the Plot of a Page==================================
/// Smallest gap around the form and the plot of a page.
pub const PAGE_MIN_GAP: f32 = PAGE_PADDING;

// Define the Padding between the Border of a Plot Card and the Plot================================
/// Padding between the border of a plot card and the plot.
pub const PLOT_CARD_PADDING: f32 = 12.0;

// Define the Spacing between the Cards Side by Side================================================
/// Gap between two cards side by side.
pub const CARD_SPACING: f32 = 30.0;

// Define the Font Size of the Label and the Text of a Form Row=====================================
/// Text size of a form.
pub const FORM_TEXT_SIZE: f32 = 18.0;

// Define the Padding inside the Text Box of a Form Row=============================================
/// Padding inside a text box.
pub const FORM_TEXT_PADDING: f32 = 5.0;

// Define the Spacing between the Widgets of a Form Row=============================================
/// Gap between the controls of a row.
pub const FORM_GAP: f32 = 12.0;

// Define the Height of a Form Row==================================================================
/// Height of a row.
pub const FORM_ROW_HEIGHT: f32 = 33.0;

// Define the Spacing between the Rows of a Form====================================================
/// Gap between two rows.
pub const FORM_ROW_SPACING: f32 = 10.0;
