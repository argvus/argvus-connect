//! The window and its behavior.

use crate::pages::{self, CONFIGURE, CONFIRM, ConfigurePage, ConfirmPage, MAIN, MainPage};
use argvus_connect_client::{
  Action, ClientEvent, ClientRequest, ClientWorker, Effect, Intent, Session, StatusView, Tone,
  read_client_file,
};
use argvus_connect_core::texts::Texts;
use argvus_theme_selector::picker;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::Receiver;

const WINDOW_TITLE: &str = "ARGVUS Connect";

pub struct Ui {
  window: gtk::ApplicationWindow,
  texts: Texts,
  worker: ClientWorker,
  events: Receiver<ClientEvent>,
  session: RefCell<Session>,
  pages: gtk::Stack,
  main: MainPage,
  configure: ConfigurePage,
  confirm: ConfirmPage,
  /// Actions listed in `main.actions`, in row order.
  shown_actions: RefCell<Vec<Action>>,
  shown_view: RefCell<Option<StatusView>>,
  /// The action waiting for confirmation.
  pending: Cell<Option<Action>>,
}

impl Ui {
  pub fn build(
    application: &gtk::Application,
    texts: Texts,
    wake: fn(),
  ) -> std::io::Result<Rc<Self>> {
    let (worker, events) = ClientWorker::spawn(wake)?;
    let window = gtk::ApplicationWindow::builder()
      .application(application)
      .title(WINDOW_TITLE)
      .decorated(false)
      .build();
    let toplevel: &gtk::Window = window.upcast_ref();
    picker::style_toplevel(toplevel, &texts.locale());
    let (width, height) = picker::APPLICATION_WINDOW_SIZE;
    toplevel.set_default_size(width, height);
    pages::install_css(toplevel);
    let panel = picker::panel(toplevel, &texts.tr("app.title"));

    let stack = gtk::Stack::builder()
      .vexpand(true)
      .transition_type(gtk::StackTransitionType::None)
      .build();
    let main = pages::main_page(&texts);
    let configure = pages::configure_page(&texts);
    let confirm = pages::confirm_page(&texts);
    stack.add_named(&main.root, Some(MAIN));
    stack.add_named(&configure.root, Some(CONFIGURE));
    stack.add_named(&confirm.root, Some(CONFIRM));
    stack.set_visible_child_name(MAIN);
    panel.append(&stack);

    let ui = Rc::new(Self {
      window,
      texts,
      worker,
      events,
      session: RefCell::new(Session::default()),
      pages: stack,
      main,
      configure,
      confirm,
      shown_actions: RefCell::new(Vec::new()),
      shown_view: RefCell::new(None),
      pending: Cell::new(None),
    });
    ui.connect_signals();
    ui.render();
    Ok(ui)
  }

  pub fn present(&self) {
    self.window.present();
    self.focus_actions();
  }

  /// Applies every queued worker event, then redraws once.
  pub fn drain(self: &Rc<Self>) {
    let mut changed = false;
    while let Ok(event) = self.events.try_recv() {
      changed = true;
      let effect = self.session.borrow_mut().apply(event, &self.texts);
      match effect {
        Some(Effect::OpenUrl(url)) => self.open_url(&url),
        Some(Effect::Configured) => self.show_main(),
        None => {}
      }
    }
    if changed {
      self.render();
    }
  }

  fn connect_signals(self: &Rc<Self>) {
    let ui = Rc::downgrade(self);
    self.main.actions.connect_row_activated(move |_, row| {
      if let Some(ui) = ui.upgrade() {
        let action = usize::try_from(row.index())
          .ok()
          .and_then(|index| ui.shown_actions.borrow().get(index).copied());
        if let Some(action) = action {
          ui.choose(action);
        }
      }
    });

    let ui = Rc::downgrade(self);
    self.confirm.choices.connect_row_activated(move |_, row| {
      if let Some(ui) = ui.upgrade() {
        let pending = ui.pending.take();
        ui.show_main();
        if row.index() > 0
          && let Some(action) = pending
        {
          ui.run(action);
        }
      }
    });

    let ui = Rc::downgrade(self);
    self.configure.choices.connect_row_activated(move |_, row| {
      let Some(ui) = ui.upgrade() else { return };
      if row == &ui.configure.save {
        ui.save_configuration();
      } else if row == &ui.configure.import {
        ui.import_client_file();
      } else {
        ui.show_main();
      }
    });

    let secret = self.configure.client_secret.clone();
    self.configure.client_id.connect_activate(move |_| {
      secret.grab_focus();
    });
    let ui = Rc::downgrade(self);
    self.configure.client_secret.connect_activate(move |_| {
      if let Some(ui) = ui.upgrade() {
        ui.save_configuration();
      }
    });

    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let ui = Rc::downgrade(self);
    keys.connect_key_pressed(move |_, key, _, _| {
      let Some(ui) = ui.upgrade() else {
        return glib::Propagation::Proceed;
      };
      ui.key_pressed(key)
    });
    self.window.add_controller(keys);
  }

  fn key_pressed(self: &Rc<Self>, key: gdk::Key) -> glib::Propagation {
    let page = self.pages.visible_child_name();
    match (page.as_deref(), key) {
      (Some(MAIN), gdk::Key::Escape) => self.window.close(),
      (Some(MAIN), gdk::Key::F5) => self.send(ClientRequest::Refresh),
      (Some(CONFIGURE | CONFIRM), gdk::Key::Escape) => {
        self.pending.set(None);
        self.show_main();
      }
      _ => return glib::Propagation::Proceed,
    }
    glib::Propagation::Stop
  }

  fn choose(self: &Rc<Self>, action: Action) {
    if let Some(question) = action.confirmation_key() {
      self.ask(action, question);
    } else {
      self.run(action);
    }
  }

  fn run(self: &Rc<Self>, action: Action) {
    let Some(status) = self.session.borrow().status().cloned() else {
      return;
    };
    match action.intent(&status) {
      Intent::Request(request) => self.send(request),
      Intent::Configure => self.show_configure(),
      Intent::OpenUrl(url) => self.open_url(&url),
      Intent::OpenFolder(path) => self.open_folder(&path),
    }
  }

  fn send(&self, request: ClientRequest) {
    self.session.borrow_mut().started(&request);
    self.worker.send(request);
    self.render();
  }

  // Pages -------------------------------------------------------------------

  fn show_main(&self) {
    self.pages.set_visible_child_name(MAIN);
    self.focus_actions();
  }

  fn show_configure(&self) {
    self.configure.notice.set_visible(false);
    self.configure.client_secret.set_text("");
    self.pages.set_visible_child_name(CONFIGURE);
    self.configure.client_id.grab_focus();
  }

  fn ask(&self, action: Action, question: &str) {
    while let Some(row) = self.confirm.choices.row_at_index(1) {
      self.confirm.choices.remove(&row);
    }
    let accept = picker::row(
      action.icon(),
      &self.texts.tr(action.label_key()),
      &self.texts.tr(action.detail_key()),
      "",
    );
    if action.is_destructive() {
      accept.add_css_class("connect-danger");
    }
    self.confirm.choices.append(&accept);
    self.confirm.question.set_text(&self.texts.tr(question));
    self.pending.set(Some(action));
    self.pages.set_visible_child_name(CONFIRM);
    // Cancel is the safe default.
    self.confirm.choices.select_row(Some(&self.confirm.cancel));
    self.confirm.cancel.grab_focus();
  }

  fn focus_actions(&self) {
    let row = self
      .main
      .actions
      .selected_row()
      .or_else(|| self.main.actions.row_at_index(0));
    if let Some(row) = row {
      self.main.actions.select_row(Some(&row));
      row.grab_focus();
    }
  }

  // Rendering ---------------------------------------------------------------

  fn render(&self) {
    let session = self.session.borrow();
    let Some(status) = session.status() else {
      self
        .main
        .headline
        .set_text(&self.texts.tr("headline.connecting"));
      self.show_notice(
        session
          .notice()
          .map(|notice| (notice.text.as_str(), notice.detail.as_str(), true)),
      );
      return;
    };
    let view = StatusView::new(status, &self.texts);
    if self.shown_view.borrow().as_ref() != Some(&view) {
      self.main.headline.set_text(&view.headline);
      self.main.status.remove_all();
      for row in &view.rows {
        let widget = picker::row(row.icon, &row.label, &row.value, "");
        widget.set_activatable(false);
        widget.set_selectable(false);
        widget.set_focusable(false);
        if row.tone == Tone::Error {
          widget.add_css_class("connect-error");
        }
        self.main.status.append(&widget);
      }
      *self.shown_view.borrow_mut() = Some(view.clone());
    }

    let busy = session
      .busy()
      .is_some()
      .then(|| self.texts.tr("notice.working"));
    let notice = session
      .notice()
      .map(|notice| {
        (
          notice.text.as_str(),
          notice.detail.as_str(),
          notice.is_error,
        )
      })
      .or_else(|| busy.as_deref().map(|text| (text, "", false)))
      .or_else(|| view.problem.as_deref().map(|text| (text, "", true)));
    self.show_notice(notice);

    let actions = session.actions();
    drop(session);
    if *self.shown_actions.borrow() != actions {
      self.replace_actions(actions);
    }
  }

  fn show_notice(&self, notice: Option<(&str, &str, bool)>) {
    let label = &self.main.notice;
    match notice {
      Some((text, detail, is_error)) => {
        label.set_text(text);
        label.set_tooltip_text((!detail.is_empty()).then_some(detail));
        if is_error {
          label.add_css_class("connect-error");
        } else {
          label.remove_css_class("connect-error");
        }
        label.set_visible(true);
      }
      None => label.set_visible(false),
    }
  }

  fn replace_actions(&self, actions: Vec<Action>) {
    let list = &self.main.actions;
    let had_focus =
      self.pages.visible_child_name().as_deref() == Some(MAIN) && list.focus_child().is_some();
    let selected = list
      .selected_row()
      .and_then(|row| usize::try_from(row.index()).ok())
      .and_then(|index| self.shown_actions.borrow().get(index).copied());
    list.remove_all();
    for action in &actions {
      let row = picker::row(
        action.icon(),
        &self.texts.tr(action.label_key()),
        &self.texts.tr(action.detail_key()),
        "",
      );
      if action.is_destructive() {
        row.add_css_class("connect-danger");
      }
      list.append(&row);
    }
    // Keep the same action selected when it is still offered.
    let index = selected
      .and_then(|action| actions.iter().position(|offered| *offered == action))
      .unwrap_or(0);
    *self.shown_actions.borrow_mut() = actions;
    if let Some(row) = i32::try_from(index)
      .ok()
      .and_then(|index| list.row_at_index(index))
    {
      list.select_row(Some(&row));
      if had_focus || GtkWindowExt::focus(&self.window).is_none() {
        row.grab_focus();
      }
    }
  }

  // Configuration form ------------------------------------------------------

  fn save_configuration(&self) {
    let client_id = self.configure.client_id.text().trim().to_owned();
    let client_secret = self.configure.client_secret.text().trim().to_owned();
    if client_id.is_empty() || client_secret.is_empty() {
      self.form_error(&self.texts.tr("configure.missing"));
      return;
    }
    self.configure.notice.set_visible(false);
    self.send(ClientRequest::Configure {
      client_id,
      client_secret,
    });
  }

  fn import_client_file(self: &Rc<Self>) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&self.texts.tr("configure.file_filter")));
    filter.add_suffix("json");
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    let dialog = gtk::FileDialog::builder()
      .title(self.texts.tr("configure.import"))
      .modal(true)
      .filters(&filters)
      .build();
    let ui = Rc::downgrade(self);
    dialog.open(
      Some(&self.window),
      None::<&gio::Cancellable>,
      move |result| {
        let Some(ui) = ui.upgrade() else { return };
        // Dismissing the dialog is not an error.
        let Some(path) = result.ok().and_then(|file| file.path()) else {
          return;
        };
        match read_client_file(&path) {
          Ok((client_id, client_secret)) => {
            ui.configure.client_id.set_text(&client_id);
            ui.configure.client_secret.set_text(&client_secret);
            ui.configure.notice.set_visible(false);
            ui.configure.choices.select_row(Some(&ui.configure.save));
            ui.configure.save.grab_focus();
          }
          Err(error) => {
            log::warn!("{error}");
            ui.form_error(&ui.texts.tr("configure.file_invalid"));
          }
        }
      },
    );
  }

  fn form_error(&self, text: &str) {
    self.configure.notice.set_text(text);
    self.configure.notice.set_visible(true);
  }

  // Launching ---------------------------------------------------------------

  fn open_url(&self, url: &str) {
    if url.is_empty() {
      return;
    }
    let ui_notice = self.main.notice.clone();
    let failure = self
      .texts
      .tr_args("notice.browser_failed", [("url", url.to_owned())]);
    gtk::UriLauncher::new(url).launch(
      Some(&self.window),
      None::<&gio::Cancellable>,
      move |result| {
        if let Err(error) = result {
          log::warn!("cannot open the sign-in page: {error}");
          // The URL stays selectable, so it can be copied into a browser.
          ui_notice.set_text(&failure);
          ui_notice.set_visible(true);
        }
      },
    );
  }

  fn open_folder(&self, path: &str) {
    let file = gio::File::for_path(path);
    gtk::FileLauncher::new(Some(&file)).launch(
      Some(&self.window),
      None::<&gio::Cancellable>,
      |result| {
        if let Err(error) = result {
          log::warn!("cannot open the folder: {error}");
        }
      },
    );
  }
}
