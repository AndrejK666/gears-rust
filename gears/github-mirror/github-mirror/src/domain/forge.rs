//! Which forge a repository lives on (ADR-0001, forge provider port).
//!
//! GitHub is the only forge the gear reads today; the kind is carried on
//! every port call and stored beside every repository so a second forge can
//! be added without another schema change.

use serde::{Deserialize, Serialize};
use toolkit_macros::domain_model;

/// The forge a repository is read from. Stored and serialised in lowercase.
#[domain_model]
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    strum::Display,
    strum::EnumString,
    strum::IntoStaticStr,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum ForgeKind {
    #[default]
    Github,
    Gitlab,
}

impl ForgeKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.into()
    }
}

/// Where a repository row came from: the forge and the API base URL it was
/// read through. Written beside the repository, its run status and its
/// active sync.
#[domain_model]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepoOrigin {
    pub forge: ForgeKind,
    /// `None` on rows written before the column existed.
    pub api_base_url: Option<String>,
}

impl RepoOrigin {
    /// A GitHub repository read through `api_base_url`.
    #[must_use]
    pub fn github(api_base_url: &str) -> Self {
        Self {
            forge: ForgeKind::Github,
            api_base_url: Some(api_base_url.to_owned()),
        }
    }
}
