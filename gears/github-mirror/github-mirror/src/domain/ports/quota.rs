//! GitHub's rate-limit pools, read live (ADR-0001 moved this off the forge
//! port: another forge has no pools in that shape).

use async_trait::async_trait;

use crate::domain::error::DomainError;
use crate::domain::ports::github::RateLimitQuota;

/// The token's quotas on a forge's rate-limit pools.
#[async_trait]
pub trait QuotaPort: Send + Sync {
    /// The token's quotas on every GitHub pool, `core` and `graphql` first,
    /// read live from `GET /rate_limit`, which GitHub does not charge for.
    ///
    /// # Errors
    /// `Internal` when GitHub cannot be reached or answers something else.
    async fn rate_limit(&self) -> Result<Vec<RateLimitQuota>, DomainError>;
}
