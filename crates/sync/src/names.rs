//! File names that Linux accepts and that never collide inside one folder.
//!
//! Google Drive allows `/` in names and several entries with the same name in
//! one folder. Neither is possible in a POSIX directory, so names are adjusted
//! here, deterministically, so they stay the same across restarts.

use argvus_connect_core::model::EntryKind;

/// Replacement for `/`: FULLWIDTH SOLIDUS looks the same and is a valid name character.
const SLASH_REPLACEMENT: char = '／';
/// Extension of the desktop links that stand for provider-native documents.
pub const LINK_EXTENSION: &str = ".desktop";

/// The base name shown for an entry, before collisions are resolved.
pub fn display_name(name: &str, kind: &EntryKind, fallback: &str) -> String {
  let mut cleaned: String = name
    .chars()
    .filter(|character| *character != '\0')
    .map(|character| {
      if character == '/' {
        SLASH_REPLACEMENT
      } else {
        character
      }
    })
    .collect();
  if cleaned.is_empty() {
    cleaned = fallback.to_owned();
  }
  if cleaned == "." || cleaned == ".." {
    cleaned = cleaned.replace('.', "．");
  }
  if matches!(kind, EntryKind::Link { .. }) && !cleaned.ends_with(LINK_EXTENSION) {
    cleaned.push_str(LINK_EXTENSION);
  }
  cleaned
}

/// The name of the `ordinal`-th entry (2, 3, …) that shares `name` in a folder:
/// `report (2).pdf`, or `Photos (2)` for folders and names without an extension.
pub fn numbered_name(name: &str, ordinal: usize, is_folder: bool) -> String {
  let split = if is_folder {
    None
  } else {
    name.rfind('.').filter(|position| *position > 0)
  };
  match split {
    Some(position) => {
      let (stem, extension) = name.split_at(position);
      format!("{stem} ({ordinal}){extension}")
    }
    None => format!("{name} ({ordinal})"),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn replaces_slashes_and_reserved_names() {
    assert_eq!(
      display_name("a/b", &EntryKind::Folder, "id"),
      "a／b".to_owned()
    );
    assert_eq!(display_name("..", &EntryKind::Folder, "id"), "．．");
    assert_eq!(display_name("", &EntryKind::Folder, "id"), "id");
  }

  #[test]
  fn native_documents_become_desktop_links() {
    let link = EntryKind::Link {
      url: "https://docs.google.com/x".to_owned(),
    };
    assert_eq!(display_name("Budget", &link, "id"), "Budget.desktop");
  }

  #[test]
  fn numbers_collisions_before_the_extension() {
    assert_eq!(numbered_name("report.pdf", 2, false), "report (2).pdf");
    assert_eq!(numbered_name(".bashrc", 3, false), ".bashrc (3)");
    assert_eq!(numbered_name("v1.0", 2, true), "v1.0 (2)");
  }
}
