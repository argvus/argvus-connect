//! Master copy of the remote entries and their inode numbers.

use crate::names::{display_name, numbered_name};
use crate::tree::{Node, NodeKind, ROOT_INODE, Tree};
use argvus_connect_core::model::{Change, EntryKind, RemoteEntry, RemoteId};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
  root_id: RemoteId,
  entries: HashMap<RemoteId, RemoteEntry>,
  /// Inode of every entry ever placed in a tree. Kept for entries that left the
  /// tree, so an entry that comes back (a folder restored from the trash)
  /// keeps its inode.
  inodes: HashMap<RemoteId, u64>,
  next_inode: u64,
}

impl Catalog {
  pub fn new(root_id: RemoteId, entries: impl IntoIterator<Item = RemoteEntry>) -> Self {
    let entries = entries
      .into_iter()
      .map(|entry| (entry.id.clone(), entry))
      .collect();
    Self {
      root_id,
      entries,
      inodes: HashMap::new(),
      next_inode: ROOT_INODE + 1,
    }
  }

  /// Rebuilds a catalog from a snapshot, keeping its inode numbers.
  pub(crate) fn restore(
    root_id: RemoteId,
    entries: Vec<RemoteEntry>,
    inodes: HashMap<RemoteId, u64>,
  ) -> Self {
    let next_inode = inodes
      .values()
      .copied()
      .max()
      .unwrap_or(ROOT_INODE)
      .max(ROOT_INODE)
      + 1;
    let mut catalog = Self::new(root_id, entries);
    catalog.inodes = inodes;
    catalog.next_inode = next_inode;
    catalog
  }

  pub fn root_id(&self) -> &RemoteId {
    &self.root_id
  }

  pub(crate) fn entries(&self) -> impl Iterator<Item = &RemoteEntry> {
    self.entries.values()
  }

  pub(crate) fn inodes(&self) -> &HashMap<RemoteId, u64> {
    &self.inodes
  }

  /// A fresh inode for an entry that does not exist remotely yet (a file
  /// being written). [`Self::adopt_inode`] gives it to the entry once created.
  pub(crate) fn reserve_inode(&mut self) -> u64 {
    let inode = self.next_inode;
    self.next_inode += 1;
    inode
  }

  /// Makes `id` use `inode`, so the kernel keeps seeing the same file.
  pub(crate) fn adopt_inode(&mut self, id: RemoteId, inode: u64) {
    self.inodes.insert(id, inode);
  }

  /// Applies a change batch. Returns whether anything changed.
  pub fn apply(&mut self, changes: Vec<Change>) -> bool {
    let mut changed = false;
    for change in changes {
      changed |= match change {
        Change::Upsert(entry) => {
          let previous = self.entries.insert(entry.id.clone(), entry.clone());
          previous.as_ref() != Some(&entry)
        }
        Change::Removed(id) => self.entries.remove(&id).is_some(),
      };
    }
    changed
  }

  /// Builds the tree of every entry reachable from the root.
  ///
  /// Entries whose parent chain does not reach the root (files shared with the
  /// account but not added to its drive) stay in the catalog but out of the tree.
  pub fn build_tree(&mut self) -> Tree {
    let mut children_by_parent: HashMap<&RemoteId, Vec<&RemoteEntry>> = HashMap::new();
    for entry in self.entries.values() {
      if let Some(parent) = &entry.parent
        && entry.id != self.root_id
      {
        children_by_parent.entry(parent).or_default().push(entry);
      }
    }

    let mut nodes = HashMap::new();
    let mut visited: HashSet<&RemoteId> = HashSet::from([&self.root_id]);
    let mut pending: VecDeque<(&RemoteId, u64)> = VecDeque::from([(&self.root_id, ROOT_INODE)]);
    let mut root = Node {
      inode: ROOT_INODE,
      id: self.root_id.clone(),
      parent: ROOT_INODE,
      name: String::new(),
      kind: NodeKind::Folder {
        children: BTreeMap::new(),
      },
      modified_unix: self
        .entries
        .get(&self.root_id)
        .map_or(0, |entry| entry.modified_unix),
    };

    while let Some((folder_id, folder_inode)) = pending.pop_front() {
      let Some(children) = children_by_parent.get_mut(folder_id) else {
        continue;
      };
      // Sorting by base name and then by ID makes the collision suffixes stable.
      let mut named: Vec<(String, &RemoteEntry)> = children
        .iter()
        .map(|entry| {
          (
            display_name(&entry.name, &entry.kind, entry.id.as_str()),
            *entry,
          )
        })
        .collect();
      named.sort_by(|left, right| {
        left
          .0
          .cmp(&right.0)
          .then_with(|| left.1.id.cmp(&right.1.id))
      });

      let mut folder_children = BTreeMap::new();
      let mut occurrences: HashMap<String, usize> = HashMap::new();
      for (base_name, entry) in named {
        // A folder cycle in a corrupted feed must not loop forever.
        if !visited.insert(&entry.id) {
          continue;
        }
        let is_folder = matches!(entry.kind, EntryKind::Folder);
        let ordinal = occurrences.entry(base_name.clone()).or_insert(0);
        *ordinal += 1;
        let mut name = if *ordinal == 1 {
          base_name.clone()
        } else {
          numbered_name(&base_name, *ordinal, is_folder)
        };
        // A numbered name can itself clash with a real one ("a (2)" next to two "a").
        while folder_children.contains_key(&name) {
          *ordinal += 1;
          name = numbered_name(&base_name, *ordinal, is_folder);
        }

        let inode = inode_for(&mut self.inodes, &mut self.next_inode, &entry.id);
        let kind = match &entry.kind {
          EntryKind::Folder => {
            pending.push_back((&entry.id, inode));
            NodeKind::Folder {
              children: BTreeMap::new(),
            }
          }
          EntryKind::File { size, revision } => NodeKind::File {
            size: *size,
            revision: revision.clone(),
          },
          EntryKind::Link { url } => NodeKind::Link {
            content: desktop_link(&name, url).into(),
          },
        };
        folder_children.insert(name.clone(), inode);
        nodes.insert(
          inode,
          Node {
            inode,
            id: entry.id.clone(),
            parent: folder_inode,
            name,
            kind,
            modified_unix: entry.modified_unix,
          },
        );
      }

      let folder = if folder_inode == ROOT_INODE {
        Some(&mut root)
      } else {
        nodes.get_mut(&folder_inode)
      };
      if let Some(Node {
        kind: NodeKind::Folder { children },
        ..
      }) = folder
      {
        *children = folder_children;
      }
    }

    nodes.insert(ROOT_INODE, root);
    Tree::from_nodes(nodes)
  }
}

fn inode_for(inodes: &mut HashMap<RemoteId, u64>, next_inode: &mut u64, id: &RemoteId) -> u64 {
  *inodes.entry(id.clone()).or_insert_with(|| {
    let inode = *next_inode;
    *next_inode += 1;
    inode
  })
}

/// Content of the `.desktop` file that opens a provider-native document.
fn desktop_link(file_name: &str, url: &str) -> String {
  let title = file_name
    .strip_suffix(crate::names::LINK_EXTENSION)
    .unwrap_or(file_name);
  // Line breaks would start a new key; the spec has no escape for them in Name.
  let single_line = |value: &str| value.replace(['\n', '\r'], " ");
  format!(
    "[Desktop Entry]\nType=Link\nName={}\nURL={}\nIcon=text-html\n",
    single_line(title),
    single_line(url)
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  fn folder(id: &str, name: &str, parent: &str) -> RemoteEntry {
    RemoteEntry {
      id: id.into(),
      name: name.to_owned(),
      parent: Some(parent.into()),
      kind: EntryKind::Folder,
      modified_unix: 10,
    }
  }

  fn file(id: &str, name: &str, parent: &str, size: u64) -> RemoteEntry {
    RemoteEntry {
      id: id.into(),
      name: name.to_owned(),
      parent: Some(parent.into()),
      kind: EntryKind::File {
        size,
        revision: format!("rev-{id}"),
      },
      modified_unix: 20,
    }
  }

  fn names(tree: &Tree, folder: u64) -> Vec<String> {
    tree
      .children(folder)
      .map(|node| node.name.clone())
      .collect()
  }

  #[test]
  fn builds_nested_folders_from_the_root() {
    let mut catalog = Catalog::new(
      "root".into(),
      [
        folder("docs", "Documents", "root"),
        file("cv", "cv.pdf", "docs", 42),
        file("orphan", "shared.txt", "someone-else", 1),
      ],
    );
    let tree = catalog.build_tree();

    assert_eq!(names(&tree, ROOT_INODE), ["Documents"]);
    let documents = tree.lookup(ROOT_INODE, "Documents").expect("folder");
    let cv = tree.lookup(documents.inode, "cv.pdf").expect("file");
    assert_eq!(cv.size(), 42);
    assert_eq!(cv.parent, documents.inode);
    assert_eq!(tree.len(), 3, "the orphan stays out of the tree");
  }

  #[test]
  fn numbers_duplicate_names_in_stable_order() {
    let mut catalog = Catalog::new(
      "root".into(),
      [
        file("b", "photo.jpg", "root", 1),
        file("a", "photo.jpg", "root", 2),
        file("c", "photo (2).jpg", "root", 3),
      ],
    );
    let tree = catalog.build_tree();

    // "c" really is called "photo (2).jpg", so the second "photo.jpg" moves on to (3).
    assert_eq!(
      names(&tree, ROOT_INODE),
      ["photo (2).jpg", "photo (3).jpg", "photo.jpg"]
    );
    let id_of = |name: &str| tree.lookup(ROOT_INODE, name).expect(name).id.0.clone();
    assert_eq!(
      id_of("photo.jpg"),
      "a",
      "the lowest ID keeps the plain name"
    );
    assert_eq!(id_of("photo (3).jpg"), "b");
    assert_eq!(id_of("photo (2).jpg"), "c");
  }

  #[test]
  fn inodes_survive_renames_moves_and_restores() {
    let mut catalog = Catalog::new(
      "root".into(),
      [folder("f", "Folder", "root"), file("x", "x.txt", "f", 1)],
    );
    let before = catalog.build_tree();
    let inode = before.lookup(ROOT_INODE, "Folder").expect("folder").inode;

    assert!(catalog.apply(vec![Change::Upsert(folder("f", "Renamed", "root"))]));
    let renamed = catalog.build_tree();
    assert_eq!(
      renamed
        .lookup(ROOT_INODE, "Renamed")
        .expect("renamed")
        .inode,
      inode
    );

    assert!(catalog.apply(vec![Change::Removed("f".into())]));
    let removed = catalog.build_tree();
    assert!(removed.lookup(ROOT_INODE, "Renamed").is_none());

    catalog.apply(vec![Change::Upsert(folder("f", "Renamed", "root"))]);
    let restored = catalog.build_tree();
    let folder_node = restored.lookup(ROOT_INODE, "Renamed").expect("restored");
    assert_eq!(folder_node.inode, inode);
    assert!(restored.lookup(folder_node.inode, "x.txt").is_some());
  }

  #[test]
  fn unchanged_upsert_reports_no_change() {
    let entry = file("x", "x.txt", "root", 1);
    let mut catalog = Catalog::new("root".into(), [entry.clone()]);
    assert!(!catalog.apply(vec![Change::Upsert(entry)]));
    assert!(!catalog.apply(vec![Change::Removed("missing".into())]));
  }

  #[test]
  fn native_documents_are_desktop_links() {
    let mut catalog = Catalog::new(
      "root".into(),
      [RemoteEntry {
        id: "doc".into(),
        name: "Plan".to_owned(),
        parent: Some("root".into()),
        kind: EntryKind::Link {
          url: "https://docs.google.com/document/d/doc".to_owned(),
        },
        modified_unix: 1,
      }],
    );
    let tree = catalog.build_tree();
    let link = tree.lookup(ROOT_INODE, "Plan.desktop").expect("link");
    let NodeKind::Link { content } = &link.kind else {
      panic!("expected a link");
    };
    assert!(content.contains("Type=Link\nName=Plan\nURL=https://docs.google.com/document/d/doc\n"));
    assert_eq!(link.size(), content.len() as u64);
  }

  #[test]
  fn folder_cycles_do_not_loop() {
    let mut catalog = Catalog::new(
      "root".into(),
      [
        folder("a", "A", "root"),
        folder("b", "B", "a"),
        // Corrupted feed: "a" is then reported under "b", closing a cycle.
        folder("a", "A", "b"),
      ],
    );
    let tree = catalog.build_tree();
    assert_eq!(tree.len(), 1, "neither folder reaches the root");
  }
}
