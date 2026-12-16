//! GTK 4 window of ARGVUS Connect.
//!
//! A regular application window (it can be moved, resized and sent to another
//! workspace) themed with the shared ARGVUS picker frame. Everything it shows
//! comes from `argvus-connect-client`; this crate only builds widgets and maps
//! keys.

mod pages;
mod ui;

use argvus_connect_core::APPLICATION_ID;
use argvus_connect_core::texts::Texts;
use gtk::glib;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
  /// Runs on the GTK thread when the client worker queued events.
  static EVENT_HANDLER: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
}

/// Called by the worker threads: hands the wake-up to the GTK thread.
fn wake_gtk_thread() {
  glib::MainContext::default().invoke(|| {
    let handler = EVENT_HANDLER.with(|slot| slot.borrow().clone());
    if let Some(handler) = handler {
      handler();
    }
  });
}

/// Opens the window and returns when it closes.
pub fn run() -> std::process::ExitCode {
  let application = gtk::Application::builder()
    .application_id(APPLICATION_ID)
    .build();
  application.connect_activate(|application| {
    // A second launch raises the open window instead of opening another one.
    if let Some(window) = application.active_window() {
      window.present();
      return;
    }
    let texts = Texts::load();
    if texts.is_right_to_left() {
      gtk::Widget::set_default_direction(gtk::TextDirection::Rtl);
    }
    match ui::Ui::build(application, texts, wake_gtk_thread) {
      Ok(ui) => {
        let handler = Rc::clone(&ui);
        EVENT_HANDLER.with(|slot| *slot.borrow_mut() = Some(Rc::new(move || handler.drain())));
        ui.present();
      }
      Err(error) => {
        log::error!("cannot start the client worker: {error}");
        application.quit();
      }
    }
  });
  // The command line was parsed already; GTK must not read it again.
  if application.run_with_args::<&str>(&[]) == glib::ExitCode::SUCCESS {
    std::process::ExitCode::SUCCESS
  } else {
    std::process::ExitCode::FAILURE
  }
}
