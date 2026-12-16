//! The three pages of the window: status, client form and confirmation.

use argvus_connect_client::{Action, StatusRow, Tone};
use argvus_connect_core::texts::Texts;
use argvus_theme::Theme;
use argvus_theme_selector::picker;
use gtk::prelude::*;
use ratatui::style::Color;

pub const MAIN: &str = "main";
pub const CONFIGURE: &str = "configure";
pub const CONFIRM: &str = "confirm";

/// Columns of the card grids.
pub const GRID_COLUMNS: usize = 2;

/// The status page: the headline, Connection and Activity & cache beside the
/// actions, then the settings and Sign out.
pub struct MainPage {
  pub root: gtk::Box,
  pub headline: gtk::Label,
  pub notice: gtk::Label,
  pub connection: gtk::Box,
  pub activity: gtk::Box,
  pub cache_bar: gtk::LevelBar,
  pub actions: gtk::Grid,
  pub configuration_heading: gtk::Label,
  pub configuration: gtk::Grid,
  pub danger: gtk::Box,
}

pub struct ConfigurePage {
  pub root: gtk::Box,
  pub client_id: gtk::Entry,
  pub client_secret: gtk::PasswordEntry,
  pub notice: gtk::Label,
  pub choices: gtk::ListBox,
  pub save: gtk::ListBoxRow,
  pub import: gtk::ListBoxRow,
}

pub struct ConfirmPage {
  pub root: gtk::Box,
  pub question: gtk::Label,
  pub choices: gtk::ListBox,
  /// The first row; the row of the action being confirmed follows it.
  pub cancel: gtk::ListBoxRow,
}

/// Styles what the shared picker frame does not, in the colors of the ARGVUS
/// theme the terminal interface uses too.
pub fn install_css(window: &gtk::Window) {
  let theme = Theme::load();
  let accent = hex(theme.accent, "#3590bd");
  let error = hex(theme.error, "#e06666");
  let warning = hex(theme.warning, "#e5c07b");
  let success = hex(theme.success, "#98c379");
  let radius = if theme.rounded_corners { "8px" } else { "0" };
  let css = format!(
    "
    .argvus-picker .connect-headline {{ border-bottom: 1px solid alpha(currentColor, .22); padding-bottom: 10px; }}
    .argvus-picker .connect-heading {{ font-size: 18px; font-weight: bold; border-bottom: 1px solid alpha(currentColor, .22); padding-bottom: 6px; margin-top: 4px; }}
    .argvus-picker button.connect-card {{ background: transparent; background-image: none; box-shadow: none; color: inherit; border: 1px solid alpha(currentColor, .35); border-radius: {radius}; padding: 12px 14px; }}
    .argvus-picker button.connect-card:hover {{ background: alpha(currentColor, .06); }}
    .argvus-picker button.connect-card:focus, .argvus-picker button.connect-card:focus-visible {{ border-color: {accent}; background: alpha({accent}, .23); outline: none; }}
    .argvus-picker .connect-danger .row-title, .argvus-picker .connect-danger .row-icon {{ color: {error}; }}
    .argvus-picker .connect-error {{ color: {error}; }}
    .argvus-picker .connect-warning {{ color: {warning}; }}
    .argvus-picker .connect-good {{ color: {success}; }}
    .argvus-picker levelbar.connect-cache trough {{ border: 1px solid alpha(currentColor, .35); border-radius: {radius}; min-height: 10px; padding: 1px; }}
    .argvus-picker levelbar.connect-cache block.filled {{ background: {accent}; border-radius: {radius}; }}
    .argvus-picker levelbar.connect-cache block.empty {{ background: transparent; }}
    .argvus-picker .connect-form entry, .argvus-picker .connect-form passwordentry {{ padding: 6px 8px; }}
    "
  );
  let provider = gtk::CssProvider::new();
  provider.load_from_string(&css);
  gtk::style_context_add_provider_for_display(
    &WidgetExt::display(window),
    &provider,
    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
  );
}

/// `#rrggbb` of a theme color; themes give RGB, `fallback` covers the rest.
fn hex(color: Color, fallback: &str) -> String {
  match color {
    Color::Rgb(red, green, blue) => format!("#{red:02x}{green:02x}{blue:02x}"),
    _ => fallback.to_owned(),
  }
}

pub fn main_page(texts: &Texts) -> MainPage {
  let root = gtk::Box::new(gtk::Orientation::Vertical, 12);

  let headline_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
  headline_row.add_css_class("connect-headline");
  let cloud = gtk::Image::from_icon_name("weather-overcast-symbolic");
  cloud.add_css_class("row-icon");
  headline_row.append(&cloud);
  let headline = gtk::Label::builder()
    .xalign(0.0)
    .wrap(true)
    .accessible_role(gtk::AccessibleRole::Status)
    .build();
  headline_row.append(&headline);
  root.append(&headline_row);

  let notice = gtk::Label::builder()
    .xalign(0.0)
    .wrap(true)
    .selectable(true)
    .visible(false)
    .accessible_role(gtk::AccessibleRole::Alert)
    .build();
  root.append(&notice);

  let content = gtk::Box::new(gtk::Orientation::Vertical, 16);
  let top = gtk::Box::new(gtk::Orientation::Horizontal, 24);

  let status = gtk::Box::new(gtk::Orientation::Vertical, 12);
  status.set_size_request(440, -1);
  status.update_property(&[gtk::accessible::Property::Label(&texts.tr("status.label"))]);
  status.append(&heading(&texts.tr("section.connection")));
  let connection = gtk::Box::new(gtk::Orientation::Vertical, 12);
  status.append(&connection);
  status.append(&heading(&texts.tr("section.activity")));
  let activity = gtk::Box::new(gtk::Orientation::Vertical, 12);
  status.append(&activity);
  let cache_bar = gtk::LevelBar::builder()
    .min_value(0.0)
    .max_value(1.0)
    .margin_start(36)
    .css_classes(["connect-cache"])
    .build();
  cache_bar.update_property(&[gtk::accessible::Property::Label(&texts.tr("row.cache"))]);
  status.append(&cache_bar);
  top.append(&status);
  top.append(&gtk::Separator::new(gtk::Orientation::Vertical));

  let actions_column = gtk::Box::new(gtk::Orientation::Vertical, 12);
  actions_column.set_hexpand(true);
  actions_column.append(&heading(&texts.tr("actions.label")));
  let actions = card_grid();
  actions.update_property(&[gtk::accessible::Property::Label(&texts.tr("actions.label"))]);
  actions_column.append(&actions);
  top.append(&actions_column);
  content.append(&top);

  let configuration_heading = heading(&texts.tr("section.configuration"));
  content.append(&configuration_heading);
  let configuration = card_grid();
  configuration.update_property(&[gtk::accessible::Property::Label(
    &texts.tr("section.configuration"),
  )]);
  content.append(&configuration);
  let danger = gtk::Box::new(gtk::Orientation::Vertical, 12);
  content.append(&danger);

  root.append(
    &gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::Never)
      .vexpand(true)
      .child(&content)
      .build(),
  );
  picker::footer(
    &root,
    &[
      ("↑ ↓ ← →", &texts.tr("hint.navigate")),
      ("Enter", &texts.tr("hint.select")),
      ("F5", &texts.tr("hint.refresh")),
      ("Esc", &texts.tr("hint.close")),
    ],
  );
  MainPage {
    root,
    headline,
    notice,
    connection,
    activity,
    cache_bar,
    actions,
    configuration_heading,
    configuration,
    danger,
  }
}

fn heading(text: &str) -> gtk::Label {
  gtk::Label::builder()
    .label(text)
    .xalign(0.0)
    .css_classes(["connect-heading"])
    .accessible_role(gtk::AccessibleRole::Heading)
    .build()
}

fn card_grid() -> gtk::Grid {
  gtk::Grid::builder()
    .column_spacing(16)
    .row_spacing(16)
    .column_homogeneous(true)
    .build()
}

/// One labelled value of the status, with its icon and an optional
/// explanation below the value.
pub fn status_row(row: &StatusRow) -> gtk::Box {
  let widget = gtk::Box::new(gtk::Orientation::Horizontal, 12);
  let icon = gtk::Image::from_icon_name(row.kind.icon());
  icon.add_css_class("row-icon");
  icon.set_valign(gtk::Align::Start);
  icon.set_margin_top(2);
  widget.append(&icon);
  let labels = gtk::Box::new(gtk::Orientation::Vertical, 3);
  let label = gtk::Label::builder()
    .label(&row.label)
    .xalign(0.0)
    .css_classes(["row-title"])
    .build();
  labels.append(&label);
  let value = gtk::Label::builder()
    .label(&row.value)
    .xalign(0.0)
    .wrap(true)
    .wrap_mode(gtk::pango::WrapMode::WordChar)
    .build();
  match row.tone {
    Tone::Normal => {}
    Tone::Good => value.add_css_class("connect-good"),
    Tone::Warning => value.add_css_class("connect-warning"),
    Tone::Error => value.add_css_class("connect-error"),
  }
  labels.append(&value);
  if let Some(detail) = &row.detail {
    labels.append(
      &gtk::Label::builder()
        .label(detail)
        .xalign(0.0)
        .wrap(true)
        .css_classes(["detail"])
        .build(),
    );
  }
  widget.append(&labels);
  // Read together, as one statement.
  widget.update_property(&[gtk::accessible::Property::Label(&format!(
    "{}: {}",
    row.label, row.value
  ))]);
  widget
}

/// The card of an action: icon, title and what it does.
pub fn card(action: Action, texts: &Texts) -> gtk::Button {
  let content = gtk::Box::new(gtk::Orientation::Horizontal, 14);
  let icon = gtk::Image::from_icon_name(action.icon());
  icon.add_css_class("row-icon");
  icon.set_valign(gtk::Align::Start);
  icon.set_margin_top(2);
  content.append(&icon);
  let labels = gtk::Box::new(gtk::Orientation::Vertical, 4);
  let title = texts.tr(action.label_key());
  labels.append(
    &gtk::Label::builder()
      .label(&title)
      .xalign(0.0)
      .css_classes(["row-title"])
      .build(),
  );
  let detail = texts.tr(action.detail_key());
  labels.append(
    &gtk::Label::builder()
      .label(&detail)
      .xalign(0.0)
      .wrap(true)
      .css_classes(["detail"])
      .build(),
  );
  content.append(&labels);
  let button = gtk::Button::builder()
    .child(&content)
    .hexpand(true)
    .css_classes(["connect-card"])
    .tooltip_text(&detail)
    .build();
  button.update_property(&[
    gtk::accessible::Property::Label(&title),
    gtk::accessible::Property::Description(&detail),
  ]);
  if action.is_destructive() {
    button.add_css_class("connect-danger");
  }
  button
}

pub fn configure_page(texts: &Texts) -> ConfigurePage {
  let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
  root.add_css_class("connect-form");
  // The picker styles entries and buttons inside an "accent-editor" box.
  root.add_css_class("accent-editor");
  let intro = gtk::Label::builder()
    .label(texts.tr("configure.intro"))
    .xalign(0.0)
    .wrap(true)
    .css_classes(["detail"])
    .build();
  root.append(&intro);

  let client_id = gtk::Entry::builder().hexpand(true).build();
  let client_secret = gtk::PasswordEntry::builder()
    .show_peek_icon(true)
    .hexpand(true)
    .build();
  for (label, field) in [
    (
      texts.tr("configure.client_id"),
      client_id.upcast_ref::<gtk::Widget>(),
    ),
    (
      texts.tr("configure.client_secret"),
      client_secret.upcast_ref::<gtk::Widget>(),
    ),
  ] {
    let caption = gtk::Label::builder()
      .label(&label)
      .xalign(0.0)
      .mnemonic_widget(field)
      .css_classes(["row-title"])
      .build();
    field.update_property(&[gtk::accessible::Property::Label(&label)]);
    root.append(&caption);
    root.append(field);
  }

  let notice = gtk::Label::builder()
    .xalign(0.0)
    .wrap(true)
    .visible(false)
    .accessible_role(gtk::AccessibleRole::Alert)
    .css_classes(["connect-error"])
    .build();
  root.append(&notice);

  let choices = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::Single)
    .build();
  let save = picker::row(
    "document-save-symbolic",
    &texts.tr("configure.save"),
    &texts.tr("configure.save.detail"),
    "",
  );
  let import = picker::row(
    "document-open-symbolic",
    &texts.tr("configure.import"),
    &texts.tr("configure.import.detail"),
    "",
  );
  let back = picker::row(
    "go-previous-symbolic",
    &texts.tr("configure.cancel"),
    "",
    "Esc",
  );
  choices.append(&save);
  choices.append(&import);
  choices.append(&back);
  root.append(&picker::scroll(&choices));
  picker::footer(
    &root,
    &[
      ("Tab", &texts.tr("hint.next_field")),
      ("Enter", &texts.tr("hint.select")),
      ("Esc", &texts.tr("hint.back")),
    ],
  );
  ConfigurePage {
    root,
    client_id,
    client_secret,
    notice,
    choices,
    save,
    import,
  }
}

pub fn confirm_page(texts: &Texts) -> ConfirmPage {
  let root = gtk::Box::new(gtk::Orientation::Vertical, 12);
  let question = gtk::Label::builder()
    .xalign(0.0)
    .wrap(true)
    .accessible_role(gtk::AccessibleRole::Alert)
    .build();
  root.append(&question);
  let choices = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::Single)
    .build();
  let cancel = picker::row(
    "go-previous-symbolic",
    &texts.tr("confirm.cancel"),
    "",
    "Esc",
  );
  choices.append(&cancel);
  root.append(&choices);
  let space = gtk::Box::new(gtk::Orientation::Vertical, 0);
  space.set_vexpand(true);
  root.append(&space);
  picker::footer(
    &root,
    &[
      ("↑ ↓", &texts.tr("hint.navigate")),
      ("Enter", &texts.tr("hint.select")),
      ("Esc", &texts.tr("hint.cancel")),
    ],
  );
  ConfirmPage {
    root,
    question,
    choices,
    cancel,
  }
}
