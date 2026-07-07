use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryId(Uuid);

impl EntryId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Default for EntryId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Location {
    Domain(String),
    App(String),
    Device(String),
    Wifi(String),
    Other(String),
}

impl Location {
    pub fn value(&self) -> &str {
        match self {
            Location::Domain(value)
            | Location::App(value)
            | Location::Device(value)
            | Location::Wifi(value)
            | Location::Other(value) => value,
        }
    }

    pub fn matches(&self, keyword: &str) -> bool {
        contains_ignore_case(self.value(), keyword)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordEntry {
    pub id: EntryId,
    pub title: String,
    pub secret: Secret,
    pub locations: Vec<Location>,
    pub tags: Vec<String>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PasswordEntry {
    pub fn new(
        title: impl Into<String>,
        secret: Secret,
        locations: Vec<Location>,
        tags: Vec<String>,
        note: Option<String>,
    ) -> Self {
        let now = Utc::now();

        Self {
            id: EntryId::new(),
            title: title.into(),
            secret,
            locations,
            tags,
            note,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn matches_keyword(&self, keyword: &str) -> bool {
        contains_ignore_case(&self.title, keyword)
            || self
                .tags
                .iter()
                .any(|tag| contains_ignore_case(tag, keyword))
            || self
                .locations
                .iter()
                .any(|location| location.matches(keyword))
    }

    pub fn matches_location(&self, keyword: &str) -> bool {
        self.locations
            .iter()
            .any(|location| location.matches(keyword))
    }
}

fn contains_ignore_case(value: &str, keyword: &str) -> bool {
    value.to_lowercase().contains(&keyword.to_lowercase())
}
