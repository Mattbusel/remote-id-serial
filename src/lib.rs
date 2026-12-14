//! Parse and check ANSI/CTA-2063-A drone serial numbers, the serial a Remote ID broadcast
//! (ASTM F3411, FAA 14 CFR Part 89) carries in its Basic ID message, and name the maker behind
//! the manufacturer code.
//!
//! ```
//! use remote_id_serial::Serial;
//!
//! let s = Serial::parse("1581C5FKD12345678").unwrap();
//! assert_eq!(s.manufacturer_code(), "1581");
//! assert_eq!(s.manufacturer_serial(), "5FKD12345678");
//! assert_eq!(s.makes(), &["DJI"]);
//!
//! // The length character must match the rest of the serial.
//! assert!(Serial::parse("1581C5FKD123").is_err());
//! ```
//!
//! `no_std`, no dependencies, no allocation.
//!
//! The manufacturer-code table comes from the FAA Remote ID Declaration of Compliance listing:
//! for each code, the makes whose accepted declarations list serial numbers with that code. It is
//! rebuilt daily at <https://github.com/Mattbusel/faa-remote-id-serials>, which also has every
//! declared serial number and serial range (make, model and status for a full serial).
//!
//! Decoding the broadcasts themselves: the [`remoteid`](https://docs.rs/remoteid) crate. Fusing
//! receivers, spotting spoofed serials and checking tracks against live FAA airspace:
//! [UAS Pro](https://uas.tensorust.com/?channel=remote-id-serial-crate&utm_source=remote-id-serial-crate).
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod codes;

use core::fmt;

/// Why a string is not an ANSI/CTA-2063-A serial number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// Shorter than 6 characters (4 code + 1 length + at least 1) or longer than 20.
    Length,
    /// A character outside 0-9 and A-Z, or the letter O or I (not allowed, to avoid confusion
    /// with 0 and 1). Lower case is not accepted: serials are broadcast in upper case.
    Character {
        /// Byte position of the bad character.
        at: usize,
    },
    /// The length character (position 5) is not 1-9 or A-F.
    LengthCode,
    /// The length character says `declared` characters follow, but `actual` do.
    LengthMismatch {
        /// Length the length character declares.
        declared: usize,
        /// Characters that actually follow it.
        actual: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Length => f.write_str("a CTA-2063-A serial has 6 to 20 characters"),
            Error::Character { at } => {
                write!(f, "character {at} is not 0-9 or A-Z (without O and I)")
            }
            Error::LengthCode => f.write_str("the 5th character (length code) must be 1-9 or A-F"),
            Error::LengthMismatch { declared, actual } => {
                write!(
                    f,
                    "the length code says {declared} characters follow, but {actual} do"
                )
            }
        }
    }
}

impl core::error::Error for Error {}

/// A well-formed ANSI/CTA-2063-A serial number, borrowed from the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Serial<'a>(&'a str);

const fn allowed(b: u8) -> bool {
    matches!(b, b'0'..=b'9' | b'A'..=b'H' | b'J'..=b'N' | b'P'..=b'Z')
}

impl<'a> Serial<'a> {
    /// Checks `s` and returns it as a serial. Surrounding NUL padding (as Basic ID messages
    /// carry it in a fixed 20-byte field) and spaces are ignored.
    pub fn parse(s: &'a str) -> Result<Self, Error> {
        let s = s.trim_matches(|c| c == '\0' || c == ' ');
        let b = s.as_bytes();
        if b.len() < 6 || b.len() > 20 {
            return Err(Error::Length);
        }
        for (i, &c) in b.iter().enumerate() {
            if i == 4 {
                continue;
            }
            if !allowed(c) {
                return Err(Error::Character { at: i });
            }
        }
        let declared = match b[4] {
            c @ b'1'..=b'9' => (c - b'0') as usize,
            c @ b'A'..=b'F' => (c - b'A' + 10) as usize,
            _ => return Err(Error::LengthCode),
        };
        let actual = b.len() - 5;
        if declared != actual {
            return Err(Error::LengthMismatch { declared, actual });
        }
        Ok(Serial(s))
    }

    /// The whole serial number.
    pub fn as_str(&self) -> &'a str {
        self.0
    }

    /// The 4-character manufacturer code (assigned by ICAO).
    pub fn manufacturer_code(&self) -> &'a str {
        &self.0[..4]
    }

    /// The manufacturer's own serial, after the length character.
    pub fn manufacturer_serial(&self) -> &'a str {
        &self.0[5..]
    }

    /// Makes whose FAA Remote ID declarations list serials with this manufacturer code; empty
    /// when the code appears in no declaration (an unlisted code is worth a second look).
    pub fn makes(&self) -> &'static [&'static str] {
        makes(self.manufacturer_code())
    }

    /// Whether the manufacturer code appears in any FAA Remote ID declaration.
    pub fn is_declared_code(&self) -> bool {
        !self.makes().is_empty()
    }
}

impl fmt::Display for Serial<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// Makes for a 4-character manufacturer code (see [`Serial::makes`]).
pub fn makes(code: &str) -> &'static [&'static str] {
    match codes::CODES.binary_search_by(|(c, _)| (*c).cmp(code)) {
        Ok(i) => codes::CODES[i].1,
        Err(_) => &[],
    }
}

/// Every manufacturer code in the table with its makes, sorted by code.
pub fn all_codes() -> impl Iterator<Item = (&'static str, &'static [&'static str])> {
    codes::CODES.iter().copied()
}

/// When the table was built (UTC, ISO 8601).
pub const TABLE_BUILT: &str = codes::GENERATED;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_splits() {
        let s = Serial::parse("2224ELV502026080001").unwrap();
        assert_eq!(s.manufacturer_code(), "2224");
        assert_eq!(s.manufacturer_serial(), "LV502026080001");
    }

    #[test]
    fn trims_nul_padding() {
        assert_eq!(
            Serial::parse("1581C5FKD12345678\0\0\0").unwrap().as_str(),
            "1581C5FKD12345678"
        );
    }

    #[test]
    fn rejects() {
        assert_eq!(Serial::parse("1581"), Err(Error::Length));
        assert_eq!(Serial::parse("1581O1"), Err(Error::LengthCode));
        assert_eq!(
            Serial::parse("15O1A1234567890"),
            Err(Error::Character { at: 2 })
        );
        assert_eq!(Serial::parse("1581G123456"), Err(Error::LengthCode));
        assert!(Serial::parse("1581512345").is_ok());
        assert_eq!(Serial::parse("15815123I5"), Err(Error::Character { at: 8 }));
        assert_eq!(
            Serial::parse("158161234"),
            Err(Error::LengthMismatch {
                declared: 6,
                actual: 4
            })
        );
        assert_eq!(Serial::parse("1581a1234567890"), Err(Error::LengthCode));
    }

    #[test]
    fn table_is_sorted_and_known_codes_resolve() {
        assert!(codes::CODES.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(makes("1581"), &["DJI"]);
        assert!(makes("ZZZZ").is_empty());
    }
}
