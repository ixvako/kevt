use super::error::UtcTimestampError;
use serde::{Deserialize, Serialize};
use std::fmt;

/// A strict UTC timestamp formatted as `YYYY-MM-DDTHH:MM:SSZ`.
///
/// Matches `generated_at` and `expires_at` in `docs/spec/feed.md`. Only UTC
/// timestamps ending in `Z` are accepted (no timezone offsets or fractional
/// seconds). Years are currently restricted to `1970..=9999`.
///
/// Fields are declared from largest unit to smallest, so derived `Ord` matches
/// chronological order. Deserialises through [`TryFrom<String>`] and
/// serialises through [`From<UtcTimestamp> for String`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct UtcTimestamp {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
}

impl UtcTimestamp {
    /// Parses a strict UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`).
    ///
    /// # Errors
    ///
    /// Returns [`UtcTimestampError`] if `text` is empty, is not 20 ASCII
    /// bytes, is missing a required separator (`-`, `T`, `:`, `Z`), or has an
    /// out-of-range date (including leap-year rules) or time.
    pub fn parse(text: &str) -> Result<Self, UtcTimestampError> {
        if text.is_empty() {
            return Err(UtcTimestampError::Empty);
        } else if !text.is_ascii() || text.len() != 20 {
            return Err(UtcTimestampError::InvalidFormat);
        }

        let year: u16 = Self::parse_digits_u16(&text[0..4], UtcTimestampError::InvalidDate)?;
        if !(1970..=9999).contains(&year) {
            return Err(UtcTimestampError::InvalidDate);
        }

        if &text[4..5] != "-" {
            return Err(UtcTimestampError::MissingLiteral);
        }

        let month: u8 = Self::parse_digits_u8(&text[5..7], UtcTimestampError::InvalidDate)?;
        if !(1..=12).contains(&month) {
            return Err(UtcTimestampError::InvalidDate);
        }

        if &text[7..8] != "-" {
            return Err(UtcTimestampError::MissingLiteral);
        }

        let day: u8 = Self::parse_digits_u8(&text[8..10], UtcTimestampError::InvalidDate)?;

        let allowed_day: u8 = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
                {
                    29
                } else {
                    28
                }
            }
            _ => return Err(UtcTimestampError::InvalidDate),
        };

        if !(1..=allowed_day).contains(&day) {
            return Err(UtcTimestampError::InvalidDate);
        }

        if &text[10..11] != "T" {
            return Err(UtcTimestampError::MissingLiteral);
        }

        let hour: u8 = Self::parse_digits_u8(&text[11..13], UtcTimestampError::InvalidTime)?;
        if !(0..=23).contains(&hour) {
            return Err(UtcTimestampError::InvalidTime);
        }

        if &text[13..14] != ":" {
            return Err(UtcTimestampError::MissingLiteral);
        }

        let minute: u8 = Self::parse_digits_u8(&text[14..16], UtcTimestampError::InvalidTime)?;
        if !(0..=59).contains(&minute) {
            return Err(UtcTimestampError::InvalidTime);
        }

        if &text[16..17] != ":" {
            return Err(UtcTimestampError::MissingLiteral);
        }

        let second: u8 = Self::parse_digits_u8(&text[17..19], UtcTimestampError::InvalidTime)?;
        if !(0..=59).contains(&second) {
            return Err(UtcTimestampError::InvalidTime);
        }

        if &text[19..20] != "Z" {
            return Err(UtcTimestampError::MissingLiteral);
        }

        Ok(UtcTimestamp {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }

    fn parse_digits_u16(text: &str, err: UtcTimestampError) -> Result<u16, UtcTimestampError> {
        if !text.chars().all(|c| c.is_ascii_digit()) {
            return Err(err);
        }
        text.parse::<u16>().map_err(|_| err)
    }

    fn parse_digits_u8(text: &str, err: UtcTimestampError) -> Result<u8, UtcTimestampError> {
        if !text.chars().all(|c| c.is_ascii_digit()) {
            return Err(err);
        }
        text.parse::<u8>().map_err(|_| err)
    }

    /// Returns the four-digit year (`1970..=9999`).
    pub fn year(&self) -> u16 {
        self.year
    }

    /// Returns the month (`1..=12`).
    pub fn month(&self) -> u8 {
        self.month
    }

    /// Returns the day of the month (`1..=31`, depending on month and year).
    pub fn day(&self) -> u8 {
        self.day
    }

    /// Returns the hour (`0..=23`).
    pub fn hour(&self) -> u8 {
        self.hour
    }

    /// Returns the minute (`0..=59`).
    pub fn minute(&self) -> u8 {
        self.minute
    }

    /// Returns the second (`0..=59`).
    pub fn second(&self) -> u8 {
        self.second
    }
}

impl fmt::Display for UtcTimestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
            self.year, self.month, self.day, self.hour, self.minute, self.second,
        )
    }
}

impl From<UtcTimestamp> for String {
    fn from(value: UtcTimestamp) -> Self {
        value.to_string()
    }
}

impl TryFrom<String> for UtcTimestamp {
    type Error = UtcTimestampError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

#[cfg(test)]
mod tests;
