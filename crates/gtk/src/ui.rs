//! The window and its behavior.

use crate::pages::{
  self, CONFIGURE, CONFIRM, ConfigurePage, ConfirmPage, GRID_COLUMNS, MAIN, MainPage,
};
use argvus_connect_client::{
  Action, ActionGrid, ClientEvent, ClientRequest, ClientWorker, Direction, Effect, Intent, Section,
  Session, StatusView, read_client_file,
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
  /// The actions the cards show, in `available_actions` order.
  shown_actions: RefCell<Vec<Action>>,
  /// The layout of the cards, for the arrow keys.
  grid: RefCell<ActionGrid>,
  cards: RefCell<Vec<(Action, gtk::Button)>>,
  /// The card that last had the focus, chosen again after a refresh.
  focused: Cell<Option<Action>>,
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
      grid: RefCell::new(ActionGrid::new(&[], GRID_COLUMNS)),
      cards: RefCell::new(Vec::new()),
      focused: Cell::new(None),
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
    let direction = match key {
      gdk::Key::Up => Some(Direction::Up),
      gdk::Key::Down => Some(Direction::Down),
      gdk::Key::Left => Some(Direction::Left),
      gdk::Key::Right => Some(Direction::Right),
      _ => None,
    };
    if let (Some(MAIN), Some(direction)) = (page.as_deref(), direction) {
      self.move_focus(direction);
      return glib::Propagation::Stop;
    }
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

  fn send(self: &Rc<Self>, request: ClientRequest) {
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

  /// Focuses the card that had the focus last, or the first card.
  fn focus_actions(&self) {
    let grid = self.grid.borrow();
    let action = self
      .focused
      .get()
      .filter(|action| grid.contains(*action))
      .or_else(|| grid.first());
    drop(grid);
    if let Some(action) = action {
      self.focus_card(action);
    }
  }

  fn focus_card(&self, action: Action) {
    let cards = self.cards.borrow();
    if let Some((_, button)) = cards.iter().find(|(card, _)| *card == action) {
      button.grab_focus();
      self.focused.set(Some(action));
    }
  }

  /// The arrows follow the grid as it is drawn, not the widget tree.
  fn move_focus(&self, direction: Direction) {
    let current = self
      .cards
      .borrow()
      .iter()
      .find(|(_, button)| button.has_focus())
      .map(|(action, _)| *action);
    let Some(current) = current else {
      self.focus_actions();
      return;
    };
    let next = self.grid.borrow().step(current, direction);
    self.focus_card(next);
  }

  // Rendering ---------------------------------------------------------------

  fn render(self: &Rc<Self>) {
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
      for (container, rows) in [
        (&self.main.connection, &view.connection),
        (&self.main.activity, &view.activity),
      ] {
        clear(container);
        for row in rows {
          container.append(&pages::status_row(row));
        }
      }
      self.main.cache_bar.set_value(view.cache_fraction);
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

  /// Rebuilds the cards, keeping the focus on the same action when it is
  /// still offered.
  fn replace_actions(self: &Rc<Self>, actions: Vec<Action>) {
    clear(&self.main.actions);
    clear(&self.main.configuration);
    clear(&self.main.danger);

    let grid = ActionGrid::new(&actions, GRID_COLUMNS);
    let mut cards = Vec::new();
    let mut line = [0_i32; 2];
    for row in grid.rows() {
      for (column, action) in row.actions.iter().enumerate() {
        let button = pages::card(*action, &self.texts);
        let ui = Rc::downgrade(self);
        let chosen = *action;
        button.connect_clicked(move |_| {
          if let Some(ui) = ui.upgrade() {
            ui.focused.set(Some(chosen));
            ui.choose(chosen);
          }
        });
        let column = i32::try_from(column).unwrap_or(0);
        let width = if row.wide {
          i32::try_from(GRID_COLUMNS).unwrap_or(2)
        } else {
          1
        };
        match row.section {
          Section::Actions => self.main.actions.attach(&button, column, line[0], width, 1),
          Section::Configuration => {
            self
              .main
              .configuration
              .attach(&button, column, line[1], width, 1);
          }
          Section::Danger => self.main.danger.append(&button),
        }
        cards.push((*action, button));
      }
      // An empty cell keeps a lone card of a narrow row one column wide.
      if !row.wide && row.actions.len() < GRID_COLUMNS {
        let filler = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        filler.set_hexpand(true);
        let column = i32::try_from(row.actions.len()).unwrap_or(1);
        match row.section {
          Section::Actions => self.main.actions.attach(&filler, column, line[0], 1, 1),
          Section::Configuration => self
            .main
            .configuration
            .attach(&filler, column, line[1], 1, 1),
          Section::Danger => {}
        }
      }
      match row.section {
        Section::Actions => line[0] += 1,
        Section::Configuration => line[1] += 1,
        Section::Danger => {}
      }
    }
    self
      .main
      .configuration_heading
      .set_visible(grid.section(Section::Configuration).next().is_some());
    *self.cards.borrow_mut() = cards;
    *self.grid.borrow_mut() = grid;
    *self.shown_actions.borrow_mut() = actions;
    // The cards are the only controls of the status page: one always has
    // the focus there, also when the first status arrives after the window.
    if self.pages.visible_child_name().as_deref() == Some(MAIN) {
      self.focus_actions();
    }
  }

  // Configuration form ------------------------------------------------------

  fn save_configuration(self: &Rc<Self>) {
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

/// Removes every child of a box or a grid.
fn clear(container: &impl IsA<gtk::Widget>) {
  let container = container.as_ref();
  while let Some(child) = container.first_child() {
    if let Some(parent) = container.downcast_ref::<gtk::Box>() {
      parent.remove(&child);
    } else if let Some(parent) = container.downcast_ref::<gtk::Grid>() {
      parent.remove(&child);
    } else {
      child.unparent();
    }
  }
}
