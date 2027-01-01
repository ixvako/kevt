/// Returns `true` if `text` is a non-empty ASCII name made only of lowercase
/// letters (`a-z`), digits (`0-9`), `-` and `_`.
///
/// Shared by [`super::Channel`] and [`super::Platform`].
pub(super) fn is_valid_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Returns `true` if `text` is a non-empty ASCII name made only of lowercase
/// letters (`a-z`), digits (`0-9`), `-`, `_` and `.`.
///
/// Used by [`super::AppId`], which also forbids leading/trailing `.` and `..`.
pub(super) fn is_valid_name_with_dots(text: &str) -> bool {
    !text.is_empty()
        && text.chars().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_' || c == '.'
        })
}
