//! State management for hooks
//!
//! This module provides abstractions for managing state across hook invocations.
//! Hooks can use state stores to persist data between executions while maintaining
//! proper isolation and cleanup.

use crate::error::Result;
use async_trait::async_trait;
use parking_lot::RwLock;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// State store trait for persisting hook state
#[async_trait]
pub trait StateStore: Send + Sync {
    /// Get a value from the store
    async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>>;

    /// Set a value in the store
    async fn set<T: Serialize + Sync>(&self, key: &str, value: &T) -> Result<()>;

    /// Delete a value from the store
    async fn delete(&self, key: &str) -> Result<()>;

    /// Check if a key exists
    async fn exists(&self, key: &str) -> Result<bool>;

    /// List all keys with an optional prefix
    async fn list_keys(&self, prefix: Option<&str>) -> Result<Vec<String>>;

    /// Clear all data in the store
    async fn clear(&self) -> Result<()>;

    /// Get metadata about the store
    fn metadata(&self) -> StoreMetadata;
}

/// Metadata about a state store
#[derive(Debug, Clone)]
pub struct StoreMetadata {
    /// Store type (e.g., "memory", "file", "redis")
    pub store_type: String,
    /// Whether the store persists between hook invocations
    pub persistent: bool,
    /// Whether the store is shared across sessions
    pub shared: bool,
    /// Additional metadata
    pub extra: HashMap<String, String>,
}

/// In-memory state store (not persistent)
pub struct MemoryStore {
    data: Arc<RwLock<HashMap<String, Vec<u8>>>>,
    metadata: StoreMetadata,
}

impl MemoryStore {
    /// Create a new memory store
    pub fn new() -> Self {
        Self {
            data: Arc::new(RwLock::new(HashMap::new())),
            metadata: StoreMetadata {
                store_type: "memory".to_string(),
                persistent: false,
                shared: false,
                extra: HashMap::new(),
            },
        }
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl StateStore for MemoryStore {
    async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let data = self.data.read();
        match data.get(key) {
            Some(bytes) => {
                let value = serde_json::from_slice(bytes)?;
                Ok(Some(value))
            }
            None => Ok(None),
        }
    }

    async fn set<T: Serialize + Sync>(&self, key: &str, value: &T) -> Result<()> {
        let bytes = serde_json::to_vec(value)?;
        self.data.write().insert(key.to_string(), bytes);
        Ok(())
    }

    async fn delete(&self, key: &str) -> Result<()> {
        self.data.write().remove(key);
        Ok(())
    }

    async fn exists(&self, key: &str) -> Result<bool> {
        Ok(self.data.read().contains_key(key))
    }

    async fn list_keys(&self, prefix: Option<&str>) -> Result<Vec<String>> {
        let data = self.data.read();
        let keys: Vec<String> = match prefix {
            Some(p) => data.keys().filter(|k| k.starts_with(p)).cloned().collect(),
            None => data.keys().cloned().collect(),
        };
        Ok(keys)
    }

    async fn clear(&self) -> Result<()> {
        self.data.write().clear();
        Ok(())
    }

    fn metadata(&self) -> StoreMetadata {
        self.metadata.clone()
    }
}

/// File-based state store (persistent)
pub struct FileStore {
    base_path: PathBuf,
    metadata: StoreMetadata,
}

impl FileStore {
    /// Create a new file store
    pub fn new(base_path: PathBuf) -> Result<Self> {
        // Ensure the directory exists
        std::fs::create_dir_all(&base_path)?;

        Ok(Self {
            base_path,
            metadata: StoreMetadata {
                store_type: "file".to_string(),
                persistent: true,
                shared: false,
                extra: HashMap::new(),
            },
        })
    }

    /// Get the file path for a key
    fn key_path(&self, key: &str) -> PathBuf {
        // Use base64 encoding to ensure filesystem-safe keys without collisions
        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
        let encoded_key = URL_SAFE_NO_PAD.encode(key.as_bytes());
        self.base_path.join(format!("{encoded_key}.json"))
    }
}

#[async_trait]
impl StateStore for FileStore {
    async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let path = self.key_path(key);
        if !path.exists() {
            return Ok(None);
        }

        let data = tokio::fs::read(&path).await?;
        let value = serde_json::from_slice(&data)?;
        Ok(Some(value))
    }

    async fn set<T: Serialize + Sync>(&self, key: &str, value: &T) -> Result<()> {
        let path = self.key_path(key);
        let data = serde_json::to_vec_pretty(value)?;
        tokio::fs::write(&path, data).await?;
        Ok(())
    }

    async fn delete(&self, key: &str) -> Result<()> {
        let path = self.key_path(key);
        if path.exists() {
            tokio::fs::remove_file(&path).await?;
        }
        Ok(())
    }

    async fn exists(&self, key: &str) -> Result<bool> {
        Ok(self.key_path(key).exists())
    }

    async fn list_keys(&self, prefix: Option<&str>) -> Result<Vec<String>> {
        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
        
        let mut keys = Vec::new();
        let mut entries = tokio::fs::read_dir(&self.base_path).await?;

        while let Some(entry) = entries.next_entry().await? {
            if let Some(name) = entry.file_name().to_str() {
                if name.ends_with(".json") {
                    let encoded_key = name.trim_end_matches(".json");
                    // Decode the base64 encoded key
                    if let Ok(decoded_bytes) = URL_SAFE_NO_PAD.decode(encoded_key) {
                        if let Ok(key) = String::from_utf8(decoded_bytes) {
                            if prefix.is_none_or(|p| key.starts_with(p)) {
                                keys.push(key);
                            }
                        }
                    }
                }
            }
        }

        Ok(keys)
    }

    async fn clear(&self) -> Result<()> {
        let mut entries = tokio::fs::read_dir(&self.base_path).await?;

        while let Some(entry) = entries.next_entry().await? {
            if let Some(name) = entry.file_name().to_str() {
                if name.ends_with(".json") {
                    tokio::fs::remove_file(entry.path()).await?;
                }
            }
        }

        Ok(())
    }

    fn metadata(&self) -> StoreMetadata {
        let mut metadata = self.metadata.clone();
        metadata.extra.insert(
            "base_path".to_string(),
            self.base_path.display().to_string(),
        );
        metadata
    }
}

/// Dynamic state store that can wrap any concrete store implementation
pub enum DynamicStore {
    Memory(Arc<MemoryStore>),
    File(Arc<FileStore>),
    SessionScoped {
        session_id: String,
        inner: Box<DynamicStore>,
    },
    Ttl {
        inner: Box<DynamicStore>,
        default_ttl: std::time::Duration,
    },
}

#[async_trait]
impl StateStore for DynamicStore {
    async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        match self {
            DynamicStore::Memory(store) => store.get(key).await,
            DynamicStore::File(store) => store.get(key).await,
            DynamicStore::SessionScoped { session_id, inner } => {
                let session_key = format!("session:{session_id}:{key}");
                inner.get(&session_key).await
            }
            DynamicStore::Ttl { inner, .. } => {
                match inner.get::<TtlValue>(key).await? {
                    Some(wrapped) => {
                        if wrapped.expires_at > std::time::SystemTime::now() {
                            let value = serde_json::from_value(wrapped.value)?;
                            Ok(Some(value))
                        } else {
                            // Expired, clean up
                            inner.delete(key).await?;
                            Ok(None)
                        }
                    }
                    None => Ok(None),
                }
            }
        }
    }

    async fn set<T: Serialize + Sync>(&self, key: &str, value: &T) -> Result<()> {
        match self {
            DynamicStore::Memory(store) => store.set(key, value).await,
            DynamicStore::File(store) => store.set(key, value).await,
            DynamicStore::SessionScoped { session_id, inner } => {
                let session_key = format!("session:{session_id}:{key}");
                inner.set(&session_key, value).await
            }
            DynamicStore::Ttl { inner, default_ttl } => {
                let expires_at = std::time::SystemTime::now() + *default_ttl;
                let wrapped = TtlValue {
                    value: serde_json::to_value(value)?,
                    expires_at,
                };
                inner.set(key, &wrapped).await
            }
        }
    }

    async fn delete(&self, key: &str) -> Result<()> {
        match self {
            DynamicStore::Memory(store) => store.delete(key).await,
            DynamicStore::File(store) => store.delete(key).await,
            DynamicStore::SessionScoped { session_id, inner } => {
                let session_key = format!("session:{session_id}:{key}");
                inner.delete(&session_key).await
            }
            DynamicStore::Ttl { inner, .. } => inner.delete(key).await,
        }
    }

    async fn exists(&self, key: &str) -> Result<bool> {
        match self {
            DynamicStore::Memory(store) => store.exists(key).await,
            DynamicStore::File(store) => store.exists(key).await,
            DynamicStore::SessionScoped { session_id, inner } => {
                let session_key = format!("session:{session_id}:{key}");
                inner.exists(&session_key).await
            }
            DynamicStore::Ttl { .. } => {
                // Check if exists and not expired
                self.get::<serde_json::Value>(key)
                    .await
                    .map(|v| v.is_some())
            }
        }
    }

    async fn list_keys(&self, prefix: Option<&str>) -> Result<Vec<String>> {
        match self {
            DynamicStore::Memory(store) => store.list_keys(prefix).await,
            DynamicStore::File(store) => store.list_keys(prefix).await,
            DynamicStore::SessionScoped { session_id, inner } => {
                let session_prefix = match prefix {
                    Some(p) => format!("session:{session_id}:{p}"),
                    None => format!("session:{session_id}:"),
                };

                let keys = inner.list_keys(Some(&session_prefix)).await?;
                let prefix_len = format!("session:{session_id}:").len();

                Ok(keys
                    .into_iter()
                    .map(|k| k[prefix_len..].to_string())
                    .collect())
            }
            DynamicStore::Ttl { inner, .. } => {
                let all_keys = inner.list_keys(prefix).await?;
                let mut valid_keys = Vec::new();

                // Filter out expired keys
                for key in all_keys {
                    if self.exists(&key).await? {
                        valid_keys.push(key);
                    }
                }

                Ok(valid_keys)
            }
        }
    }

    async fn clear(&self) -> Result<()> {
        match self {
            DynamicStore::Memory(store) => store.clear().await,
            DynamicStore::File(store) => store.clear().await,
            DynamicStore::SessionScoped { session_id, inner } => {
                let keys = inner
                    .list_keys(Some(&format!("session:{session_id}:")))
                    .await?;
                for key in keys {
                    inner.delete(&key).await?;
                }
                Ok(())
            }
            DynamicStore::Ttl { inner, .. } => inner.clear().await,
        }
    }

    fn metadata(&self) -> StoreMetadata {
        match self {
            DynamicStore::Memory(store) => store.metadata(),
            DynamicStore::File(store) => store.metadata(),
            DynamicStore::SessionScoped { session_id, inner } => {
                let mut metadata = inner.metadata();
                metadata
                    .extra
                    .insert("session_id".to_string(), session_id.clone());
                metadata
            }
            DynamicStore::Ttl { inner, default_ttl } => {
                let mut metadata = inner.metadata();
                metadata
                    .extra
                    .insert("ttl_enabled".to_string(), "true".to_string());
                metadata.extra.insert(
                    "default_ttl_secs".to_string(),
                    default_ttl.as_secs().to_string(),
                );
                metadata
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
struct TtlValue {
    value: serde_json::Value,
    expires_at: std::time::SystemTime,
}

/// Builder for creating state stores
pub struct StateStoreBuilder {
    store_type: StoreType,
    session_scoped: Option<String>,
    ttl: Option<std::time::Duration>,
}

enum StoreType {
    Memory,
    File(PathBuf),
}

impl StateStoreBuilder {
    /// Create a memory store builder
    pub fn memory() -> Self {
        Self {
            store_type: StoreType::Memory,
            session_scoped: None,
            ttl: None,
        }
    }

    /// Create a file store builder
    pub fn file(path: PathBuf) -> Self {
        Self {
            store_type: StoreType::File(path),
            session_scoped: None,
            ttl: None,
        }
    }

    /// Make the store session-scoped
    pub fn session_scoped(mut self, session_id: String) -> Self {
        self.session_scoped = Some(session_id);
        self
    }

    /// Add TTL support
    pub fn with_ttl(mut self, ttl: std::time::Duration) -> Self {
        self.ttl = Some(ttl);
        self
    }

    /// Build the state store
    pub fn build(self) -> Result<DynamicStore> {
        let mut store = match self.store_type {
            StoreType::Memory => DynamicStore::Memory(Arc::new(MemoryStore::new())),
            StoreType::File(path) => DynamicStore::File(Arc::new(FileStore::new(path)?)),
        };

        // Wrap with session scope if requested
        if let Some(session_id) = self.session_scoped {
            store = DynamicStore::SessionScoped {
                session_id,
                inner: Box::new(store),
            };
        }

        // Wrap with TTL if requested
        if let Some(ttl) = self.ttl {
            store = DynamicStore::Ttl {
                inner: Box::new(store),
                default_ttl: ttl,
            };
        }

        Ok(store)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_memory_store() {
        let store = MemoryStore::new();

        // Test set and get
        store.set("key1", &"value1").await.unwrap();
        let value: Option<String> = store.get("key1").await.unwrap();
        assert_eq!(value, Some("value1".to_string()));

        // Test exists
        assert!(store.exists("key1").await.unwrap());
        assert!(!store.exists("key2").await.unwrap());

        // Test delete
        store.delete("key1").await.unwrap();
        assert!(!store.exists("key1").await.unwrap());

        // Test list keys
        store.set("prefix:a", &1).await.unwrap();
        store.set("prefix:b", &2).await.unwrap();
        store.set("other", &3).await.unwrap();

        let keys = store.list_keys(Some("prefix:")).await.unwrap();
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&"prefix:a".to_string()));
        assert!(keys.contains(&"prefix:b".to_string()));
    }

    #[tokio::test]
    async fn test_session_store() {
        let store = StateStoreBuilder::memory()
            .session_scoped("session123".to_string())
            .build()
            .unwrap();

        // Set in session
        store.set("key1", &"value1").await.unwrap();

        // Verify it's prefixed internally
        let value: Option<String> = store.get("key1").await.unwrap();
        assert_eq!(value, Some("value1".to_string()));

        // List keys should not include prefix
        let keys = store.list_keys(None).await.unwrap();
        assert_eq!(keys, vec!["key1"]);
    }

    #[tokio::test]
    async fn test_ttl_store() {
        let store = StateStoreBuilder::memory()
            .with_ttl(std::time::Duration::from_secs(1))
            .build()
            .unwrap();

        // Set with default TTL
        store.set("key1", &"value1").await.unwrap();

        // Should exist immediately
        assert!(store.exists("key1").await.unwrap());

        // Wait for expiration
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;

        // Should be expired
        assert!(!store.exists("key1").await.unwrap());
        let value: Option<String> = store.get("key1").await.unwrap();
        assert_eq!(value, None);
    }

    #[tokio::test]
    async fn test_store_builder() {
        let store = StateStoreBuilder::memory()
            .session_scoped("test-session".to_string())
            .with_ttl(std::time::Duration::from_secs(60))
            .build()
            .unwrap();

        let metadata = store.metadata();
        assert_eq!(metadata.store_type, "memory");
        assert!(metadata.extra.contains_key("session_id"));
        assert!(metadata.extra.contains_key("ttl_enabled"));
    }
}
