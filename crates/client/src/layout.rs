//! How the actions are laid out on screen, and how the arrow keys move
//! between them.
//!
//! Both interfaces draw the same grid. The first action spans the whole
//! width; the other actions follow in rows of `columns` cards. The settings
//! come next, and signing out, which loses the sign-in and the cache, stays
//! alone at the end.

use crate::actions::Action;

/// The part of the screen an action belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
  Actions,
  Configuration,
  Danger,
}

/// A direction of the arrow keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
  Up,
  Down,
  Left,
  Right,
}

/// One row of cards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridRow {
  pub section: Section,
  pub actions: Vec<Action>,
  /// The card spans the whole width instead of one column.
  pub wide: bool,
}

/// The actions of a status, in rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionGrid {
  rows: Vec<GridRow>,
}

impl ActionGrid {
  /// Lays out `actions`, in the order [`crate::available_actions`] gives,
  /// with at most `columns` cards a row.
  pub fn new(actions: &[Action], columns: usize) -> Self {
    let columns = columns.max(1);
    let mut main = Vec::new();
    let mut configuration = Vec::new();
    let mut danger = Vec::new();
    for (position, &action) in actions.iter().enumerate() {
      match section_of(action, position) {
        Section::Actions => main.push(action),
        Section::Configuration => configuration.push(action),
        Section::Danger => danger.push(action),
      }
    }
    let mut rows = Vec::new();
    if let Some((&first, rest)) = main.split_first() {
      rows.push(GridRow {
        section: Section::Actions,
        actions: vec![first],
        wide: true,
      });
      push_rows(&mut rows, Section::Actions, rest, columns, false);
    }
    push_rows(
      &mut rows,
      Section::Configuration,
      &configuration,
      columns,
      false,
    );
    push_rows(&mut rows, Section::Danger, &danger, 1, true);
    Self { rows }
  }

  pub fn rows(&self) -> &[GridRow] {
    &self.rows
  }

  /// The rows of one section, in order.
  pub fn section(&self, section: Section) -> impl Iterator<Item = &GridRow> {
    self.rows.iter().filter(move |row| row.section == section)
  }

  pub fn first(&self) -> Option<Action> {
    self
      .rows
      .first()
      .and_then(|row| row.actions.first().copied())
  }

  pub fn last(&self) -> Option<Action> {
    self.rows.last().and_then(|row| row.actions.last().copied())
  }

  pub fn contains(&self, action: Action) -> bool {
    self.locate(action).is_some()
  }

  /// The action reached from `from` in `direction`. Up and down keep the
  /// column when the next row has one; at an edge the selection stays.
  pub fn step(&self, from: Action, direction: Direction) -> Action {
    let Some((row, column)) = self.locate(from) else {
      return self.first().unwrap_or(from);
    };
    let target = match direction {
      Direction::Left => column.checked_sub(1).map(|column| (row, column)),
      Direction::Right => Some((row, column + 1)),
      Direction::Up => row.checked_sub(1).map(|row| (row, column)),
      Direction::Down => Some((row + 1, column)),
    };
    let Some((row, column)) = target else {
      return from;
    };
    let Some(cards) = self.rows.get(row).map(|row| &row.actions) else {
      return from;
    };
    match direction {
      Direction::Left | Direction::Right => cards.get(column).copied().unwrap_or(from),
      Direction::Up | Direction::Down => cards[column.min(cards.len() - 1)],
    }
  }

  fn locate(&self, action: Action) -> Option<(usize, usize)> {
    self.rows.iter().enumerate().find_map(|(row, cards)| {
      cards
        .actions
        .iter()
        .position(|card| *card == action)
        .map(|column| (row, column))
    })
  }
}

/// Settings go to their own section, except the client setup when it is the
/// only way forward (then it comes first in the list).
fn section_of(action: Action, position: usize) -> Section {
  match action {
    Action::SignOut => Section::Danger,
    Action::Configure if position == 0 => Section::Actions,
    Action::Configure | Action::EnableAutostart | Action::DisableAutostart => {
      Section::Configuration
    }
    _ => Section::Actions,
  }
}

fn push_rows(
  rows: &mut Vec<GridRow>,
  section: Section,
  actions: &[Action],
  columns: usize,
  wide: bool,
) {
  rows.extend(actions.chunks(columns).map(|chunk| GridRow {
    section,
    actions: chunk.to_vec(),
    wide,
  }));
}

#[cfg(test)]
mod tests {
  use super::*;
  use Action::*;

  /// What a mounted, read-only account offers, in `available_actions` order.
  const MOUNTED: [Action; 8] = [
    OpenFolder,
    Unmount,
    SignIn,
    SyncNow,
    ClearCache,
    EnableAutostart,
    Configure,
    SignOut,
  ];

  fn layout(grid: &ActionGrid) -> Vec<(Section, Vec<Action>)> {
    grid
      .rows()
      .iter()
      .map(|row| (row.section, row.actions.clone()))
      .collect()
  }

  #[test]
  fn the_first_action_spans_the_row_and_sign_out_stands_apart() {
    let grid = ActionGrid::new(&MOUNTED, 2);
    assert_eq!(
      layout(&grid),
      [
        (Section::Actions, vec![OpenFolder]),
        (Section::Actions, vec![Unmount, SignIn]),
        (Section::Actions, vec![SyncNow, ClearCache]),
        (Section::Configuration, vec![EnableAutostart, Configure]),
        (Section::Danger, vec![SignOut]),
      ]
    );
  }

  #[test]
  fn one_column_stacks_every_card() {
    let grid = ActionGrid::new(&MOUNTED, 1);
    assert_eq!(grid.rows().len(), MOUNTED.len());
  }

  #[test]
  fn setting_up_the_client_comes_first_when_nothing_else_works() {
    let grid = ActionGrid::new(&[Configure, EnableAutostart], 2);
    assert_eq!(
      layout(&grid),
      [
        (Section::Actions, vec![Configure]),
        (Section::Configuration, vec![EnableAutostart]),
      ]
    );
  }

  #[test]
  fn arrows_move_across_rows_and_columns() {
    let grid = ActionGrid::new(&MOUNTED, 2);
    assert_eq!(grid.step(OpenFolder, Direction::Down), Unmount);
    assert_eq!(grid.step(Unmount, Direction::Right), SignIn);
    assert_eq!(grid.step(SignIn, Direction::Down), ClearCache);
    assert_eq!(grid.step(ClearCache, Direction::Down), Configure);
    assert_eq!(grid.step(Configure, Direction::Down), SignOut);
    // The wide row has one column: going up from the right card lands on it.
    assert_eq!(grid.step(SignIn, Direction::Up), OpenFolder);
  }

  #[test]
  fn arrows_stop_at_the_edges() {
    let grid = ActionGrid::new(&MOUNTED, 2);
    assert_eq!(grid.step(OpenFolder, Direction::Up), OpenFolder);
    assert_eq!(grid.step(OpenFolder, Direction::Left), OpenFolder);
    assert_eq!(grid.step(SignIn, Direction::Right), SignIn);
    assert_eq!(grid.step(SignOut, Direction::Down), SignOut);
  }

  #[test]
  fn an_action_that_left_the_grid_selects_the_first() {
    let grid = ActionGrid::new(&[SignIn, Configure], 2);
    assert_eq!(grid.step(OpenFolder, Direction::Down), SignIn);
  }
}
