//! Reads byte ranges of remote files through the block cache.

use crate::blocks::{BLOCK_SIZE, BlockCache};
use argvus_connect_core::model::RemoteId;
use argvus_connect_core::provider::{CloudProvider, ProviderError};
use std::sync::Arc;

/// Serves reads from the cache and downloads the missing blocks.
pub struct BlockReader {
  cache: Arc<BlockCache>,
  provider: Arc<dyn CloudProvider>,
}

impl BlockReader {
  pub fn new(cache: Arc<BlockCache>, provider: Arc<dyn CloudProvider>) -> Self {
    Self { cache, provider }
  }

  /// Up to `length` bytes of the file from `offset`; fewer only at the end of the file.
  pub fn read(
    &self,
    id: &RemoteId,
    revision: &str,
    file_size: u64,
    offset: u64,
    length: u64,
  ) -> Result<Vec<u8>, ProviderError> {
    let end = offset.saturating_add(length).min(file_size);
    if offset >= end {
      return Ok(Vec::new());
    }
    let mut data = Vec::with_capacity((end - offset) as usize);
    let first_block = offset / BLOCK_SIZE;
    let last_block = (end - 1) / BLOCK_SIZE;
    for index in first_block..=last_block {
      let block = self.block(id, revision, file_size, index)?;
      let block_start = index * BLOCK_SIZE;
      let from = offset.saturating_sub(block_start) as usize;
      let to = ((end - block_start) as usize).min(block.len());
      if from >= to {
        // The provider returned less than the size it announced.
        break;
      }
      data.extend_from_slice(&block[from..to]);
    }
    Ok(data)
  }

  fn block(
    &self,
    id: &RemoteId,
    revision: &str,
    file_size: u64,
    index: u64,
  ) -> Result<Vec<u8>, ProviderError> {
    if let Some(block) = self.cache.get(id, revision, index) {
      return Ok(block);
    }
    let start = index * BLOCK_SIZE;
    let length = BLOCK_SIZE.min(file_size - start);
    let block = self.provider.read_range(id, start, length)?;
    // A full disk must not break reading: the block is still returned.
    if let Err(error) = self.cache.put(id, revision, index, &block) {
      log::warn!("cannot cache block {index} of {}: {error}", id.as_str());
    }
    Ok(block)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use argvus_connect_core::model::{ChangeBatch, RemoteEntry};
  use std::sync::atomic::{AtomicUsize, Ordering};

  /// Provider whose file content is the byte offset modulo 251.
  struct PatternProvider {
    downloads: AtomicUsize,
  }

  impl CloudProvider for PatternProvider {
    fn account_name(&self) -> Result<String, ProviderError> {
      Ok(String::new())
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
    fn changes_since(&self, _: &str) -> Result<ChangeBatch, ProviderError> {
      Err(ProviderError::Protocol("unused".to_owned()))
    }
    fn read_range(&self, _: &RemoteId, offset: u64, length: u64) -> Result<Vec<u8>, ProviderError> {
      self.downloads.fetch_add(1, Ordering::SeqCst);
      Ok(
        (offset..offset + length)
          .map(|byte| (byte % 251) as u8)
          .collect(),
      )
    }
  }

  fn expected(offset: u64, length: u64) -> Vec<u8> {
    (offset..offset + length)
      .map(|byte| (byte % 251) as u8)
      .collect()
  }

  #[test]
  fn reads_across_block_boundaries_and_reuses_the_cache() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let cache = Arc::new(BlockCache::open(directory.path().into(), u64::MAX).expect("cache"));
    let provider = Arc::new(PatternProvider {
      downloads: AtomicUsize::new(0),
    });
    let reader = BlockReader::new(cache, provider.clone());
    let id = RemoteId::from("big");
    let file_size = BLOCK_SIZE * 2 + 100;

    let offset = BLOCK_SIZE - 10;
    let data = reader.read(&id, "r", file_size, offset, 30).expect("read");
    assert_eq!(data, expected(offset, 30));
    assert_eq!(provider.downloads.load(Ordering::SeqCst), 2);

    let again = reader
      .read(&id, "r", file_size, offset, 30)
      .expect("read again");
    assert_eq!(again, data);
    assert_eq!(
      provider.downloads.load(Ordering::SeqCst),
      2,
      "served from cache"
    );
  }

  #[test]
  fn stops_at_end_of_file() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let cache = Arc::new(BlockCache::open(directory.path().into(), u64::MAX).expect("cache"));
    let reader = BlockReader::new(
      cache,
      Arc::new(PatternProvider {
        downloads: AtomicUsize::new(0),
      }),
    );
    let id = RemoteId::from("small");

    assert_eq!(
      reader.read(&id, "r", 10, 4, 100).expect("tail"),
      expected(4, 6)
    );
    assert!(
      reader
        .read(&id, "r", 10, 10, 5)
        .expect("past end")
        .is_empty()
    );
    assert!(
      reader
        .read(&id, "r", 0, 0, 5)
        .expect("empty file")
        .is_empty()
    );
  }
}
