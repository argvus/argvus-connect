//! An in-memory drive for the unit tests: reads, uploads and metadata changes.

use argvus_connect_core::model::{ChangeBatch, EntryKind, RemoteEntry, RemoteId};
use argvus_connect_core::provider::{
  CloudProvider, CloudWriter, MetadataChange, ProviderError, StorageQuota, UPLOAD_PART_ALIGNMENT,
  UploadSession, UploadTarget,
};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

#[derive(Default)]
pub(crate) struct MemoryDrive {
  state: Mutex<State>,
}

#[derive(Default)]
struct State {
  files: HashMap<RemoteId, (RemoteEntry, Vec<u8>)>,
  sessions: HashMap<String, (UploadTarget, Vec<u8>)>,
  next_id: usize,
  /// Every part received, as (offset, length, last).
  parts: Vec<(u64, usize, bool)>,
}

impl MemoryDrive {
  fn lock(&self) -> MutexGuard<'_, State> {
    self.state.lock().expect("drive")
  }

  pub(crate) fn insert(&self, id: &str, content: &[u8]) {
    let entry = file_entry(id, "root", &format!("{id}.bin"), content.len(), 0);
    self
      .lock()
      .files
      .insert(id.into(), (entry, content.to_vec()));
  }

  pub(crate) fn content(&self, id: &RemoteId) -> Vec<u8> {
    self.lock().files[id].1.clone()
  }

  pub(crate) fn parts(&self) -> Vec<(u64, usize, bool)> {
    self.lock().parts.clone()
  }
}

fn file_entry(id: &str, parent: &str, name: &str, size: usize, revision: usize) -> RemoteEntry {
  RemoteEntry {
    id: id.into(),
    name: name.to_owned(),
    parent: Some(parent.into()),
    kind: EntryKind::File {
      size: size as u64,
      revision: format!("r{revision}"),
    },
    modified_unix: 0,
  }
}

impl CloudProvider for MemoryDrive {
  fn account_name(&self) -> Result<String, ProviderError> {
    Ok("test@example.com".to_owned())
  }
  fn root_id(&self) -> Result<RemoteId, ProviderError> {
    Ok("root".into())
  }
  fn list_all(&self) -> Result<Vec<RemoteEntry>, ProviderError> {
    Ok(Vec::new())
  }
  fn start_change_token(&self) -> Result<String, ProviderError> {
    Ok(String::new())
  }
  fn changes_since(&self, token: &str) -> Result<ChangeBatch, ProviderError> {
    Ok(ChangeBatch {
      changes: Vec::new(),
      next_token: token.to_owned(),
    })
  }
  fn read_range(&self, id: &RemoteId, offset: u64, length: u64) -> Result<Vec<u8>, ProviderError> {
    let state = self.lock();
    let content = &state
      .files
      .get(id)
      .ok_or_else(|| ProviderError::NotFound(id.0.clone()))?
      .1;
    let start = (offset as usize).min(content.len());
    let end = ((offset + length) as usize).min(content.len());
    Ok(content[start..end].to_vec())
  }
}

impl CloudWriter for MemoryDrive {
  fn create_folder(&self, parent: &RemoteId, name: &str) -> Result<RemoteEntry, ProviderError> {
    let mut state = self.lock();
    state.next_id += 1;
    Ok(RemoteEntry {
      id: RemoteId(format!("folder-{}", state.next_id)),
      name: name.to_owned(),
      parent: Some(parent.clone()),
      kind: EntryKind::Folder,
      modified_unix: 0,
    })
  }

  fn start_upload(
    &self,
    target: &UploadTarget,
    _: Option<i64>,
  ) -> Result<UploadSession, ProviderError> {
    let mut state = self.lock();
    state.next_id += 1;
    let session = format!("session-{}", state.next_id);
    state
      .sessions
      .insert(session.clone(), (target.clone(), Vec::new()));
    Ok(UploadSession(session))
  }

  fn upload_part(
    &self,
    session: &UploadSession,
    offset: u64,
    data: &[u8],
    total: Option<u64>,
  ) -> Result<Option<RemoteEntry>, ProviderError> {
    let mut state = self.lock();
    state.parts.push((offset, data.len(), total.is_some()));
    let (target, received) = state.sessions.get_mut(&session.0).expect("session");
    assert_eq!(offset, received.len() as u64, "parts arrive in order");
    if total.is_none() {
      assert_eq!(data.len() as u64 % UPLOAD_PART_ALIGNMENT, 0, "aligned part");
    }
    received.extend_from_slice(data);
    let Some(total) = total else {
      return Ok(None);
    };
    assert_eq!(received.len() as u64, total, "the total matches");
    let (target, content) = (target.clone(), std::mem::take(received));
    state.next_id += 1;
    let revision = state.next_id;
    let (id, parent, name) = match target {
      UploadTarget::New { parent, name } => (format!("file-{revision}"), parent.0, name),
      UploadTarget::Replace { id } => {
        let (entry, _) = &state.files[&id];
        (
          id.0.clone(),
          entry.parent.clone().expect("parent").0,
          entry.name.clone(),
        )
      }
    };
    let entry = file_entry(&id, &parent, &name, content.len(), revision);
    state.files.insert(RemoteId(id), (entry.clone(), content));
    Ok(Some(entry))
  }

  fn cancel_upload(&self, session: &UploadSession) {
    self.lock().sessions.remove(&session.0);
  }

  fn update(&self, id: &RemoteId, change: &MetadataChange) -> Result<RemoteEntry, ProviderError> {
    let mut state = self.lock();
    let (entry, _) = state
      .files
      .get_mut(id)
      .ok_or_else(|| ProviderError::NotFound(id.0.clone()))?;
    if let Some(name) = &change.name {
      name.clone_into(&mut entry.name);
    }
    if let Some((_, to)) = &change.parent {
      entry.parent = Some(to.clone());
    }
    if let Some(time) = change.modified_unix {
      entry.modified_unix = time;
    }
    Ok(entry.clone())
  }

  fn trash(&self, id: &RemoteId) -> Result<(), ProviderError> {
    self.lock().files.remove(id);
    Ok(())
  }

  fn quota(&self) -> Result<StorageQuota, ProviderError> {
    Ok(StorageQuota {
      used: 0,
      limit: None,
    })
  }
}
