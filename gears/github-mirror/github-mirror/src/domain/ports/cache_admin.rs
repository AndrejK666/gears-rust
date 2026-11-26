//! The HTTP cache's administration: clear, expire and measure what a forge
//! client stored (ADR-0001 moved these off the forge port).

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use toolkit_security::AccessScope;

use crate::domain::error::DomainError;

/// Administration of the cached responses a forge client keeps. The GitHub
/// client answers it, since only it knows which URLs a repository's pages
/// are cached under.
#[async_trait]
pub trait CacheAdminPort: Send + Sync {
    /// Drop cached responses for one owner, or one `owner/name` repository,
    /// and report how many entries went (DESIGN §4 `clear_cache`). `repo_ids`
    /// are the GitHub ids of the repositories concerned: the pages GitHub
    /// links as `/repositories/{id}/...` are cached under that form and would
    /// otherwise survive the clear.
    ///
    /// # Errors
    /// Storage failures.
    async fn clear_cache(
        &self,
        scope: &AccessScope,
        tenant_id: uuid::Uuid,
        owner: &str,
        name: Option<&str>,
        repo_ids: &[i64],
    ) -> Result<u64, DomainError>;

    /// # Errors
    /// Storage failures.
    async fn expire_cache(
        &self,
        scope: &AccessScope,
        tenant_id: uuid::Uuid,
        fetched_before: DateTime<Utc>,
    ) -> Result<u64, DomainError>;

    /// Bytes the cache holds for one `owner/name` repository, matched exactly
    /// as `clear_cache` matches, so `status` can show what a clear would free.
    ///
    /// # Errors
    /// Storage failures.
    async fn cache_size(
        &self,
        scope: &AccessScope,
        tenant_id: uuid::Uuid,
        owner: &str,
        name: &str,
        repo_ids: &[i64],
    ) -> Result<u64, DomainError>;
}
