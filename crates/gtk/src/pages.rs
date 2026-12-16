//! The three pages of the window: status, client form and confirmation.

use argvus_connect_core::texts::Texts;
use argvus_theme_selector::picker;
use gtk::prelude::*;

/// CSS for what the shared picker frame does not style.
const EXTRA_CSS: &str = "
  .argvus-picker .connect-error { color: #e06666; }
  .argvus-picker .connect-danger .row-title { color: #e06666; }
  .argvus-picker .connect-form entry, .argvus-picker .connect-form passwordentry { padding: 6px 8px; }
  .argvus-picker .connect-status row { border-bottom-color: transparent; padding: 4px 12px; }
";

pub const MAIN: &str = "main";
pub const CONFIGURE: &str = "configure";
pub const CONFIRM: &str = "confirm";

pub struct MainPage {
  pub root: gtk::Box,
  pub headline: gtk::Label,
  pub status: gtk::ListBox,
  pub notice: gtk::Label,
  pub actions: gtk::ListBox,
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

pub fn install_css(window: &gtk::Window) {
  let provider = gtk::CssProvider::new();
  provider.load_from_string(EXTRA_CSS);
  gtk::style_context_add_provider_for_display(
    &WidgetExt::display(window),
    &provider,
    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
  );
}

pub fn main_page(texts: &Texts) -> MainPage {
  let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
  let headline = gtk::Label::builder()
    .xalign(0.0)
    .wrap(true)
    .accessible_role(gtk::AccessibleRole::Status)
    .css_classes(["row-title"])
    .build();
  root.append(&headline);

  let status = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::None)
    .can_focus(false)
    .css_classes(["connect-status"])
    .build();
  status.update_property(&[gtk::accessible::Property::Label(&texts.tr("status.label"))]);
  root.append(&status);

  let notice = gtk::Label::builder()
    .xalign(0.0)
    .wrap(true)
    .selectable(true)
    .visible(false)
    .accessible_role(gtk::AccessibleRole::Alert)
    .build();
  root.append(&notice);

  let actions = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::Single)
    .build();
  actions.update_property(&[gtk::accessible::Property::Label(&texts.tr("actions.label"))]);
  root.append(&picker::scroll(&actions));
  picker::footer(
    &root,
    &[
      ("↑ ↓", &texts.tr("hint.navigate")),
      ("Enter", &texts.tr("hint.select")),
      ("F5", &texts.tr("hint.refresh")),
      ("Esc", &texts.tr("hint.close")),
    ],
  );
  MainPage {
    root,
    headline,
    status,
    notice,
    actions,
  }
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
