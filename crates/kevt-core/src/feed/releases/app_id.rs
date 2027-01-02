use super::error::AppIdError;
use super::shared::is_valid_name_with_dots;
use serde::{Deserialize, Serialize};

/// A stable, reverse-DNS style application identifier, such as
/// `com.acme.monitor`.
///
/// Matches the `id` field in `docs/spec/app-registration.md` and
/// `docs/spec/feed.md`. Must be non-empty, ASCII lowercase (`a-z`), digits
/// (`0-9`), `.`, `-` and `_`, with no leading or trailing `.` and no `..`
/// (so it is safe to use in file and directory names across platforms).
///
/// Deserialises through [`TryFrom<String>`] so invalid identifiers cannot
/// bypass validation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct AppId(String);

impl AppId {
    /// Parses an application identifier.
    ///
    /// # Errors
    ///
    /// Returns [`AppIdError`] if `text` is empty, contains disallowed
    /// characters, starts or ends with `.`, or contains `..`.
    pub fn parse(text: &str) -> Result<Self, AppIdError> {
        if is_valid_name_with_dots(text)
            && !text.starts_with('.')
            && !text.contains("..")
            && !text.ends_with('.')
        {
            Ok(Self(text.to_owned()))
        } else {
            Err(AppIdError)
        }
    }

    /// Returns the validated application identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for AppId {
    type Error = AppIdError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

#[cfg(test)]
mod tests;
