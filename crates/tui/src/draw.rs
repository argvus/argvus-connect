//! Rendering of the TUI.
//!
//! The main screen follows the ARGVUS Connect panel: the headline, then
//! Connection and Activity & cache beside the grid of actions, then the
//! settings, and Sign out on its own at the end. Narrow terminals stack the
//! status above the actions; short ones drop the descriptions of the cards
//! and scroll so that the chosen card stays in view.

use crate::app::{App, Screen};
use crate::form::{Field, Form};
use argvus_connect_client::{
  AccountState, Action, ActionGrid, GridRow, RowKind, Section, Status, StatusRow, StatusView, Tone,
};
use argvus_theme::Theme;
use argvus_tui::chrome::{draw_live_header, draw_too_small};
use argvus_tui::confirm::{ConfirmDialog, draw_confirm};
use argvus_tui::icons;
use argvus_tui::picker::{self, footer};
use argvus_tui::text::display_width;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Gauge, Paragraph, Wrap};

/// Characters shown instead of the client secret.
const MASK: char = '•';

/// Body width from which the status and the actions sit side by side.
const SIDE_BY_SIDE_WIDTH: u16 = 110;
/// Width from which the cards go two a row.
const PAIR_WIDTH: u16 = 70;
/// Columns taken by the icon before a label.
const ICON_COLUMNS: u16 = 4;
/// Columns between two cards of a row.
const CARD_GAP: u16 = 2;

/// Nerd Fonts: nf-md-cloud_outline
const CLOUD: &str = "\u{f0163}";
/// Nerd Fonts: nf-md-folder_open
const FOLDER_OPEN: &str = "\u{f0770}";
/// Nerd Fonts: nf-md-eject
const EJECT: &str = "\u{f01ea}";
/// Nerd Fonts: nf-md-login
const LOGIN: &str = "\u{f0342}";
/// Nerd Fonts: nf-md-logout
const LOGOUT: &str = "\u{f0343}";
/// Nerd Fonts: nf-md-web
const WEB: &str = "\u{f059f}";
/// Nerd Fonts: nf-md-harddisk
const HARDDISK: &str = "\u{f02ca}";
/// Nerd Fonts: nf-md-pencil
const PENCIL: &str = "\u{f03eb}";

pub fn draw(frame: &mut Frame, app: &App, theme: &Theme) {
  let area = frame.area();
  frame.render_widget(Block::new().bg(theme.background).fg(theme.foreground), area);
  if area.width < argvus_tui::MIN_WIDTH || area.height < argvus_tui::MIN_HEIGHT {
    draw_too_small(
      frame,
      area,
      theme,
      &app.texts.tr("tui.too_small"),
      &app.texts.tr("tui.minimum"),
      &app.texts.tr("tui.current"),
    );
    return;
  }
  let [header, body, footer_area] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Fill(1),
    Constraint::Length(2),
  ])
  .areas(area.inner(Margin::new(1, 0)));
  let busy = app.session.busy().map(|_| app.texts.tr("notice.working"));
  draw_live_header(
    frame,
    header,
    theme,
    &app.texts.tr("app.title"),
    busy.as_deref(),
  );

  match &app.screen {
    Screen::Main | Screen::Confirm(..) => {
      draw_main(frame, body, app, theme);
      footer(
        frame,
        footer_area,
        theme,
        &[
          ("↑ ↓ ← →", &app.texts.tr("hint.navigate")),
          ("Enter", &app.texts.tr("hint.select")),
          ("F5", &app.texts.tr("hint.refresh")),
          ("Esc", &app.texts.tr("hint.close")),
        ],
      );
    }
    Screen::Configure(form) => {
      draw_form(frame, body, app, form, theme);
      footer(
        frame,
        footer_area,
        theme,
        &[
          ("Tab", &app.texts.tr("hint.next_field")),
          ("Enter", &app.texts.tr("hint.select_field")),
          ("Ctrl+U", &app.texts.tr("hint.clear_field")),
          ("Esc", &app.texts.tr("hint.back")),
        ],
      );
    }
  }

  if let Screen::Confirm(action, state) = &app.screen {
    let question = action
      .confirmation_key()
      .map(|key| app.texts.tr(key))
      .unwrap_or_default();
    draw_confirm(
      frame,
      area,
      theme,
      ConfirmDialog {
        title: &app.texts.tr(action.label_key()),
        message: &question,
        confirm: &app.texts.tr(action.label_key()),
        cancel: &app.texts.tr("confirm.cancel"),
        danger: action.is_destructive(),
        deadline: None,
      },
      state,
    );
  }
}

// Main screen ---------------------------------------------------------------

/// Something the main screen draws. `Placed` gives it a place.
enum Item<'a> {
  Heading(&'static str),
  Status(&'a StatusRow),
  CacheGauge,
  /// The line between the status and the actions; drawn even when cut.
  Divider,
  Card(Action),
}

/// An item and its place, in rows counted from the top of the content.
struct Placed<'a> {
  item: Item<'a>,
  area: Rect,
}

/// Places items one below the other in a band.
struct Column<'i, 'a> {
  items: &'i mut Vec<Placed<'a>>,
  band: Rect,
  y: u16,
}

impl<'i, 'a> Column<'i, 'a> {
  fn new(items: &'i mut Vec<Placed<'a>>, band: Rect) -> Self {
    Self {
      items,
      band,
      y: band.y,
    }
  }

  fn push(&mut self, item: Item<'a>, height: u16) {
    self.items.push(Placed {
      item,
      area: Rect::new(self.band.x, self.y, self.band.width, height),
    });
    self.y += height;
  }

  fn height(&self) -> u16 {
    self.y - self.band.y
  }
}

/// What the layout of a frame depends on.
struct Panel<'a> {
  app: &'a App,
  theme: &'a Theme,
  view: &'a StatusView,
  grid: &'a ActionGrid,
  selected: Option<Action>,
  /// Whether the cards show their description.
  details: bool,
}

fn draw_main(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let Some(status) = app.session.status() else {
    draw_connecting(frame, area, app, theme);
    return;
  };
  let columns = if area.width >= PAIR_WIDTH { 2 } else { 1 };
  let grid = app.grid(columns);
  let view = StatusView::new(status, &app.texts);
  let mut panel = Panel {
    app,
    theme,
    view: &view,
    grid: &grid,
    selected: app.selected(&grid),
    details: true,
  };

  let mut stack = Stack::new(area);
  draw_headline(frame, stack.take(2), &panel);
  let notes = notes(&panel, status);
  let notes_height = wrapped_height(&notes, area.width);
  if notes_height > 0 {
    frame.render_widget(
      Paragraph::new(notes).wrap(Wrap { trim: false }),
      stack.take(notes_height),
    );
  }
  let content = stack.rest();

  let (mut items, mut height) = panel.place(content.width);
  if height > content.height {
    panel.details = false;
    (items, height) = panel.place(content.width);
  }
  let scroll = app.scroll_to(panel.selected_area(&items), content.height, height);
  for placed in &items {
    panel.draw_item(frame, content, scroll, placed);
  }
}

fn draw_connecting(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let mut lines = vec![Line::from(app.texts.tr("headline.connecting"))];
  if let Some(notice) = app.session.notice() {
    lines.push(Line::from(""));
    lines.push(Line::styled(
      notice.text.clone(),
      Style::new().fg(theme.error),
    ));
    lines.push(Line::styled(
      notice.detail.clone(),
      Style::new().fg(theme.muted),
    ));
  }
  frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn draw_headline(frame: &mut Frame, area: Rect, panel: &Panel) {
  let theme = panel.theme;
  frame.render_widget(
    Paragraph::new(Line::from(vec![
      Span::styled(format!("{CLOUD}  "), Style::new().fg(theme.accent)),
      Span::raw(panel.view.headline.clone()),
    ]))
    .block(
      Block::new()
        .borders(Borders::BOTTOM)
        .border_style(Style::new().fg(theme.border)),
    ),
    area,
  );
}

/// The sign-in address, a notice of the last request or the status problem.
fn notes(panel: &Panel, status: &Status) -> Vec<Line<'static>> {
  let theme = panel.theme;
  let mut lines = Vec::new();
  if status.account == AccountState::SigningIn && !status.login_url.is_empty() {
    // Shown in full: without a browser on this machine, the user copies it.
    lines.push(Line::styled(
      panel.app.texts.tr("tui.sign_in_url"),
      Style::new().fg(theme.muted),
    ));
    lines.push(Line::styled(
      status.login_url.clone(),
      Style::new().fg(theme.link),
    ));
  }
  let notice = panel
    .app
    .session
    .notice()
    .map(|notice| (notice.text.clone(), notice.detail.clone(), notice.is_error))
    .or_else(|| {
      panel
        .view
        .problem
        .clone()
        .map(|text| (text, String::new(), true))
    });
  if let Some((text, detail, is_error)) = notice {
    let color = if is_error {
      theme.error
    } else {
      theme.foreground
    };
    lines.push(Line::styled(text, Style::new().fg(color)));
    if !detail.is_empty() {
      lines.push(Line::styled(detail, Style::new().fg(theme.muted)));
    }
  }
  if !lines.is_empty() {
    lines.push(Line::from(""));
  }
  lines
}

impl<'a> Panel<'a> {
  // Layout ------------------------------------------------------------------

  /// Places every item in a band `width` wide; returns them and the height
  /// they take.
  fn place(&self, width: u16) -> (Vec<Placed<'a>>, u16) {
    let mut items = Vec::new();
    let top = if width >= SIDE_BY_SIDE_WIDTH {
      let status_width = width * 2 / 5;
      let actions_x = status_width + 3;
      let left = self.place_status(&mut items, Rect::new(0, 0, status_width, 0));
      let right = self.place_cards(
        &mut items,
        Rect::new(actions_x, 0, width - actions_x, 0),
        Section::Actions,
        Some("actions.label"),
      );
      let height = left.max(right);
      items.push(Placed {
        item: Item::Divider,
        area: Rect::new(status_width + 1, 0, 1, height),
      });
      height
    } else {
      let status = if width >= PAIR_WIDTH {
        // Connection and Activity & cache side by side save rows.
        let half = (width - CARD_GAP) / 2;
        let connection = self.place_connection(&mut items, Rect::new(0, 0, half, 0));
        let activity = self.place_activity(
          &mut items,
          Rect::new(half + CARD_GAP, 0, width - half - CARD_GAP, 0),
        );
        connection.max(activity) + 1
      } else {
        self.place_status(&mut items, Rect::new(0, 0, width, 0))
      };
      status
        + self.place_cards(
          &mut items,
          Rect::new(0, status, width, 0),
          Section::Actions,
          Some("actions.label"),
        )
    };
    let mut y = top + 1;
    y += self.place_cards(
      &mut items,
      Rect::new(0, y, width, 0),
      Section::Configuration,
      Some("section.configuration"),
    );
    y += self.place_cards(&mut items, Rect::new(0, y, width, 0), Section::Danger, None);
    (items, y)
  }

  /// Places Connection and Activity & cache from the top of `band`;
  /// returns their height.
  fn place_status(&self, items: &mut Vec<Placed<'a>>, band: Rect) -> u16 {
    let connection = self.place_connection(items, band);
    let below = Rect {
      y: band.y + connection + 1,
      ..band
    };
    connection + 1 + self.place_activity(items, below)
  }

  fn place_connection(&self, items: &mut Vec<Placed<'a>>, band: Rect) -> u16 {
    let mut column = Column::new(items, band);
    column.push(Item::Heading("section.connection"), 2);
    for row in &self.view.connection {
      column.push(Item::Status(row), status_row_height(row, band.width));
    }
    column.height()
  }

  fn place_activity(&self, items: &mut Vec<Placed<'a>>, band: Rect) -> u16 {
    let mut column = Column::new(items, band);
    column.push(Item::Heading("section.activity"), 2);
    for row in &self.view.activity {
      column.push(Item::Status(row), status_row_height(row, band.width));
      if row.kind == RowKind::Cache {
        column.push(Item::CacheGauge, 1);
      }
    }
    column.height()
  }

  /// Places the cards of `section` from the top of `band`, under `heading`
  /// when one is given; returns their height (0 without cards).
  fn place_cards(
    &self,
    items: &mut Vec<Placed<'a>>,
    band: Rect,
    section: Section,
    heading: Option<&'static str>,
  ) -> u16 {
    let rows: Vec<&GridRow> = self.grid.section(section).collect();
    if rows.is_empty() {
      return 0;
    }
    let mut y = band.y;
    if let Some(heading) = heading {
      items.push(Placed {
        item: Item::Heading(heading),
        area: Rect::new(band.x, y, band.width, 2),
      });
      y += 2;
    }
    for row in rows {
      let cells = card_cells(row, self.grid_columns(), band.width);
      let height = cells
        .iter()
        .zip(&row.actions)
        .map(|(cell, action)| self.card_height(*action, cell.width))
        .max()
        .unwrap_or(0);
      for (cell, action) in cells.into_iter().zip(&row.actions) {
        items.push(Placed {
          item: Item::Card(*action),
          area: Rect::new(band.x + cell.x, y, cell.width, height),
        });
      }
      y += height;
    }
    y - band.y
  }

  fn card_height(&self, action: Action, width: u16) -> u16 {
    if !self.details {
      return 3;
    }
    // Two borders, the title, the description.
    let text_width = width.saturating_sub(2 + ICON_COLUMNS + 1);
    3 + text_height(&self.app.texts.tr(action.detail_key()), text_width)
  }

  /// Cards a row in the narrow rows of the grid.
  fn grid_columns(&self) -> u16 {
    let columns = self
      .grid
      .rows()
      .iter()
      .filter(|row| !row.wide)
      .map(|row| row.actions.len())
      .max()
      .unwrap_or(1);
    u16::try_from(columns).unwrap_or(1)
  }

  fn selected_area(&self, items: &[Placed]) -> Option<Rect> {
    items.iter().find_map(|placed| match placed.item {
      Item::Card(action) if Some(action) == self.selected => Some(placed.area),
      _ => None,
    })
  }

  // Drawing -----------------------------------------------------------------

  /// Draws `placed` in `viewport`, scrolled down by `scroll` rows. Items cut
  /// by the edges are left out, so that no card shows half a frame.
  fn draw_item(&self, frame: &mut Frame, viewport: Rect, scroll: u16, placed: &Placed) {
    let top = placed.area.y;
    let bottom = top + placed.area.height;
    let visible = scroll..=scroll + viewport.height;
    let area = Rect {
      x: viewport.x + placed.area.x,
      y: viewport.y + top.saturating_sub(scroll),
      ..placed.area
    };
    match placed.item {
      Item::Divider => {
        let start = top.max(scroll);
        let end = bottom.min(scroll + viewport.height);
        if end > start {
          let area = Rect {
            y: viewport.y + start - scroll,
            height: end - start,
            ..area
          };
          frame.render_widget(
            Block::new()
              .borders(Borders::LEFT)
              .border_style(Style::new().fg(self.theme.border)),
            area,
          );
        }
      }
      _ if !(visible.contains(&top) && visible.contains(&bottom)) => {}
      Item::Heading(key) => self.draw_heading(frame, area, key),
      Item::Status(row) => self.draw_status_row(frame, area, row),
      Item::CacheGauge => self.draw_gauge(frame, area),
      Item::Card(action) => self.draw_card(frame, area, action),
    }
  }

  fn draw_heading(&self, frame: &mut Frame, area: Rect, key: &str) {
    frame.render_widget(
      Paragraph::new(Line::from(self.app.texts.tr(key)).bold()).block(
        Block::new()
          .borders(Borders::BOTTOM)
          .border_style(Style::new().fg(self.theme.border)),
      ),
      area,
    );
  }

  fn draw_status_row(&self, frame: &mut Frame, area: Rect, row: &StatusRow) {
    let theme = self.theme;
    let [icon, text] =
      Layout::horizontal([Constraint::Length(ICON_COLUMNS), Constraint::Fill(1)]).areas(area);
    frame.render_widget(
      Paragraph::new(Span::styled(
        format!(" {}", row_icon(row.kind)),
        Style::new().fg(theme.accent),
      )),
      icon,
    );
    let mut lines = vec![
      Line::from(row.label.clone()).bold(),
      Line::styled(row.value.clone(), tone_style(row.tone, theme)),
    ];
    if let Some(detail) = &row.detail {
      lines.push(Line::styled(detail.clone(), Style::new().fg(theme.muted)));
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), text);
  }

  fn draw_gauge(&self, frame: &mut Frame, area: Rect) {
    let area = Rect {
      x: area.x + ICON_COLUMNS,
      width: area.width.saturating_sub(ICON_COLUMNS + 1),
      ..area
    };
    frame.render_widget(
      Gauge::default()
        .ratio(self.view.cache_fraction)
        .label("")
        .gauge_style(Style::new().fg(self.theme.accent).bg(self.theme.surface)),
      area,
    );
  }

  fn draw_card(&self, frame: &mut Frame, area: Rect, action: Action) {
    let theme = self.theme;
    let chosen = self.selected == Some(action);
    let color = if action.is_destructive() {
      theme.error
    } else {
      theme.accent
    };
    let mut block = Block::bordered()
      .border_type(if theme.rounded_corners {
        BorderType::Rounded
      } else {
        BorderType::Plain
      })
      .border_style(Style::new().fg(if chosen { theme.accent } else { theme.border }));
    if chosen {
      block = block.bg(theme.surface);
    }
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [icon, text] = Layout::horizontal([Constraint::Length(ICON_COLUMNS), Constraint::Fill(1)])
      .areas(inner.inner(Margin::new(1, 0)));
    frame.render_widget(
      Paragraph::new(Span::styled(action_icon(action), Style::new().fg(color))),
      icon,
    );
    let title_style = if action.is_destructive() {
      Style::new().fg(theme.error).bold()
    } else if chosen {
      picker::accent(theme)
    } else {
      Style::new().fg(theme.foreground).bold()
    };
    let mut lines = vec![Line::styled(
      self.app.texts.tr(action.label_key()),
      title_style,
    )];
    if self.details {
      lines.push(Line::styled(
        self.app.texts.tr(action.detail_key()),
        Style::new().fg(theme.muted),
      ));
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), text);
  }
}

fn status_row_height(row: &StatusRow, width: u16) -> u16 {
  let text_width = width.saturating_sub(ICON_COLUMNS);
  1 + text_height(&row.value, text_width)
    + row
      .detail
      .as_ref()
      .map_or(0, |detail| text_height(detail, text_width))
}

/// The horizontal place of each card of `row` in a band `width` wide: wide
/// rows take everything, the others share `columns` equal cells.
fn card_cells(row: &GridRow, columns: u16, width: u16) -> Vec<Rect> {
  if row.wide {
    return vec![Rect::new(0, 0, width, 0)];
  }
  let columns = columns.max(1);
  let cell = width.saturating_sub(CARD_GAP * (columns - 1)) / columns;
  (0..row.actions.len())
    .map(|index| {
      let index = u16::try_from(index).unwrap_or(0);
      Rect::new(index * (cell + CARD_GAP), 0, cell, 0)
    })
    .collect()
}

fn row_icon(kind: RowKind) -> &'static str {
  match kind {
    RowKind::Account => icons::USER,
    RowKind::Folder => icons::FOLDER,
    RowKind::Access => PENCIL,
    RowKind::Updates => icons::SYNC,
    RowKind::Cache => icons::DATABASE,
  }
}

fn action_icon(action: Action) -> &'static str {
  match action {
    Action::Configure => icons::WRENCH,
    Action::SignIn => LOGIN,
    Action::OpenSignInPage => WEB,
    Action::CancelSignIn => icons::CANCEL,
    Action::OpenFolder => FOLDER_OPEN,
    Action::Mount => HARDDISK,
    Action::Unmount => EJECT,
    Action::SyncNow => icons::REFRESH,
    Action::ClearCache => icons::CLEAN,
    Action::EnableAutostart | Action::DisableAutostart => icons::AUTOSTART,
    Action::SignOut => LOGOUT,
  }
}

// Configure form --------------------------------------------------------------

fn draw_form(frame: &mut Frame, area: Rect, app: &App, form: &Form, theme: &Theme) {
  let mut lines = vec![
    Line::from(app.texts.tr("configure.intro")).fg(theme.muted),
    Line::from(""),
  ];
  for field in Field::ALL {
    let focused = form.focused() == field;
    let value = match field {
      Field::ClientSecret => MASK.to_string().repeat(form.value(field).chars().count()),
      _ => form.value(field).to_owned(),
    };
    let label_style = if focused {
      picker::accent(theme)
    } else {
      Style::new().bold()
    };
    lines.push(Line::styled(app.texts.tr(field.label_key()), label_style));
    let cursor = if focused { "▏" } else { "" };
    let field_style = if focused {
      Style::new().fg(theme.foreground).bg(theme.surface)
    } else {
      Style::new().fg(theme.foreground)
    };
    lines.push(Line::styled(format!(" {value}{cursor} "), field_style));
    if field == Field::File {
      lines.push(Line::styled(
        app.texts.tr("tui.client_file_hint"),
        Style::new().fg(theme.muted),
      ));
    }
    lines.push(Line::from(""));
  }
  if let Some(error) = &form.error {
    lines.push(Line::styled(error.clone(), Style::new().fg(theme.error)));
  }
  frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

// Helpers -------------------------------------------------------------------

fn tone_style(tone: Tone, theme: &Theme) -> Style {
  match tone {
    Tone::Normal => Style::new().fg(theme.foreground),
    Tone::Good => Style::new().fg(theme.success),
    Tone::Warning => Style::new().fg(theme.warning),
    Tone::Error => Style::new().fg(theme.error),
  }
}

/// Rows `text` takes once wrapped to `width` columns (an estimate: words
/// can push a line to wrap a little earlier).
fn text_height(text: &str, width: u16) -> u16 {
  let width = usize::from(width.max(1));
  u16::try_from(display_width(text).div_ceil(width).max(1)).unwrap_or(u16::MAX)
}

/// Rows `lines` take once wrapped to `width` columns.
fn wrapped_height(lines: &[Line], width: u16) -> u16 {
  let width = usize::from(width.max(1));
  let rows: usize = lines
    .iter()
    .map(|line| line.width().div_ceil(width).max(1))
    .sum();
  u16::try_from(rows).unwrap_or(u16::MAX)
}

/// Hands out the rows of an area from the top, never past its end.
struct Stack {
  area: Rect,
  used: u16,
}

impl Stack {
  fn new(area: Rect) -> Self {
    Self { area, used: 0 }
  }

  fn take(&mut self, height: u16) -> Rect {
    let height = height.min(self.area.height.saturating_sub(self.used));
    let rect = Rect {
      y: self.area.y + self.used,
      height,
      ..self.area
    };
    self.used += height;
    rect
  }

  fn rest(&mut self) -> Rect {
    let height = self.area.height.saturating_sub(self.used);
    self.take(height)
  }
}
