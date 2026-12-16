//! Rendering of the TUI.

use crate::app::{App, Screen};
use crate::form::{Field, Form};
use argvus_connect_client::{AccountState, StatusView, Tone};
use argvus_theme::Theme;
use argvus_tui::chrome::{draw_live_header, draw_too_small};
use argvus_tui::confirm::{ConfirmDialog, draw_confirm};
use argvus_tui::picker::{self, footer};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, Paragraph, Wrap};

/// Characters shown instead of the client secret.
const MASK: char = '•';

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
  .areas(area.inner(ratatui::layout::Margin::new(1, 0)));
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
          ("↑↓", &app.texts.tr("hint.navigate")),
          ("Enter", &app.texts.tr("hint.select")),
          ("r", &app.texts.tr("hint.refresh")),
          ("q", &app.texts.tr("hint.close")),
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

fn draw_main(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let Some(status) = app.session.status() else {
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
    return;
  };
  let view = StatusView::new(status, &app.texts);
  let mut lines = vec![Line::from(view.headline.clone()).bold(), Line::from("")];
  let label_width = view
    .rows
    .iter()
    .map(|row| argvus_tui::text::display_width(&row.label))
    .max()
    .unwrap_or(0);
  for row in &view.rows {
    let padding = label_width.saturating_sub(argvus_tui::text::display_width(&row.label));
    lines.push(Line::from(vec![
      Span::styled(
        format!("{}{}  ", row.label, " ".repeat(padding)),
        Style::new().fg(theme.muted),
      ),
      Span::styled(row.value.clone(), tone_style(row.tone, theme)),
    ]));
  }
  if status.account == AccountState::SigningIn && !status.login_url.is_empty() {
    // Shown in full: without a browser on this machine, the user copies it.
    lines.push(Line::from(""));
    lines.push(Line::styled(
      app.texts.tr("tui.sign_in_url"),
      Style::new().fg(theme.muted),
    ));
    lines.push(Line::styled(
      status.login_url.clone(),
      Style::new().fg(theme.link),
    ));
  }
  let notice = app
    .session
    .notice()
    .map(|notice| (notice.text.clone(), notice.detail.clone(), notice.is_error))
    .or_else(|| view.problem.clone().map(|text| (text, String::new(), true)));
  if let Some((text, detail, is_error)) = notice {
    let color = if is_error {
      theme.error
    } else {
      theme.foreground
    };
    lines.push(Line::from(""));
    lines.push(Line::styled(text, Style::new().fg(color)));
    if !detail.is_empty() {
      lines.push(Line::styled(detail, Style::new().fg(theme.muted)));
    }
  }

  let actions = app.actions();
  let status_height = u16::try_from(wrapped_height(&lines, area.width) + 1).unwrap_or(u16::MAX);
  let action_height = u16::try_from(actions.len() + 2).unwrap_or(u16::MAX);
  let [status_area, actions_area] = Layout::vertical([
    Constraint::Max(status_height),
    Constraint::Min(action_height.min(area.height / 2)),
  ])
  .areas(area);
  frame.render_widget(
    Paragraph::new(lines).wrap(Wrap { trim: false }),
    status_area,
  );

  let items: Vec<ListItem> = actions
    .iter()
    .map(|action| {
      let title = app.texts.tr(action.label_key());
      let detail = app.texts.tr(action.detail_key());
      let title_style = if action.is_destructive() {
        Style::new().fg(theme.error).bold()
      } else {
        Style::new().bold()
      };
      ListItem::new(Line::from(vec![
        Span::styled(title, title_style),
        Span::styled(format!("  {detail}"), Style::new().fg(theme.muted)),
      ]))
    })
    .collect();
  let list = List::new(items)
    .block(
      Block::bordered()
        .title(format!(" {} ", app.texts.tr("actions.label")))
        .border_style(Style::new().fg(theme.border)),
    )
    .highlight_style(picker::selected(theme))
    .highlight_symbol("› ");
  let mut state = ListState::default().with_selected((!actions.is_empty()).then_some(app.selected));
  frame.render_stateful_widget(list, actions_area, &mut state);
}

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

fn tone_style(tone: Tone, theme: &Theme) -> Style {
  match tone {
    Tone::Normal => Style::new().fg(theme.foreground),
    Tone::Good => Style::new().fg(theme.success),
    Tone::Warning => Style::new().fg(theme.warning),
    Tone::Error => Style::new().fg(theme.error),
  }
}

/// Rows `lines` take once wrapped to `width` columns. Long values such as the
/// mount path wrap, and the status area must make room for them.
fn wrapped_height(lines: &[Line], width: u16) -> usize {
  let width = usize::from(width.max(1));
  lines
    .iter()
    .map(|line| line.width().div_ceil(width).max(1))
    .sum()
}
