//! Normalized presentation helpers for legacy report addresses.

use std::fmt;
use std::sync::OnceLock;

use regex::Regex;

use super::legacy_base::{AddressGroup, HouseNumberKind};

/// An owned, normalized view of selected legacy address components.
///
/// This view is intended for presentation and application-specific import
/// adapters. It does not replace the raw [`AddressGroup`], require any field,
/// infer a country, or restrict identifiers to machine integers.
#[derive(Clone, Default, Eq, PartialEq)]
pub struct NormalizedAddressParts {
    /// Trimmed street and house/orientation-number line, when available.
    pub street_with_number: Option<String>,
    /// Trimmed municipality, possibly separated from a combined postal line.
    pub municipality: Option<String>,
    /// Explicit or heuristically separated postal code, retaining internal spaces.
    pub postal_code: Option<String>,
}

impl fmt::Debug for NormalizedAddressParts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("NormalizedAddressParts([REDACTED])")
    }
}

impl AddressGroup {
    /// Returns a trimmed presentation view without modifying the raw address.
    ///
    /// Evidentiary house numbers use `č. ev.`; descriptive numbers use `č. p.`
    /// only when no street is present. Other or absent kinds receive no kind
    /// label. An orientation number is appended after `/` only when a house
    /// number is present.
    ///
    /// When the dedicated postal-code field is blank, a combined municipality
    /// field is heuristically split using Czech numeric postal codes, 4–8 digit
    /// numeric prefixes, two three-character alphanumeric prefix groups,
    /// five-digit suffixes, and grouped numeric suffixes. This is presentation
    /// logic, not an official ČÚZK validation rule. An explicit postal code
    /// always takes precedence, and internal postal-code spaces are retained.
    pub fn normalized_parts(&self) -> NormalizedAddressParts {
        let street = non_blank(self.street_name.as_deref());
        let house_number = non_blank(self.house_number.as_deref());
        let orientation_number = non_blank(self.orientation_number.as_deref());
        let mut street_with_number = street.unwrap_or_default().to_owned();
        if let Some(house_number) = house_number {
            match self.house_number_kind.as_ref() {
                Some(HouseNumberKind::Evidentiary) => street_with_number.push_str(" č. ev. "),
                Some(HouseNumberKind::Descriptive) if street.is_none() => {
                    street_with_number.push_str(" č. p. ");
                }
                _ if !street_with_number.is_empty() => street_with_number.push(' '),
                _ => {}
            }
            street_with_number.push_str(house_number);
            if let Some(orientation_number) = orientation_number {
                street_with_number.push('/');
                street_with_number.push_str(orientation_number);
            }
        }

        let mut municipality = non_blank(self.municipality.as_deref());
        let mut postal_code = non_blank(self.postal_code.as_deref());
        if postal_code.is_none()
            && let Some(source) = municipality
            && let Some((split_municipality, split_postal_code)) = split_postal_municipality(source)
        {
            municipality = non_blank(Some(split_municipality));
            postal_code = Some(split_postal_code);
        }

        NormalizedAddressParts {
            street_with_number: non_blank(Some(&street_with_number)).map(str::to_owned),
            municipality: municipality.map(str::to_owned),
            postal_code: postal_code.map(str::to_owned),
        }
    }
}

fn non_blank(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

fn postal_municipality_regexes() -> &'static [Regex] {
    static REGEXES: OnceLock<Vec<Regex>> = OnceLock::new();
    REGEXES.get_or_init(|| {
        [
            r"^(?<postalCode>\d{3} ?\d{2}) (?<municipality>.*)$",
            r"^(?<postalCode>\d{4,8}) (?<municipality>.*)$",
            r"^(?<postalCode>[a-zA-Z0-9]{3} [a-zA-Z0-9]{3}) (?<municipality>.*)$",
            r"^(?<municipality>.*) (?<postalCode>\d{5})$",
            r"^(?<municipality>.*) (?<postalCode>\d{2,3} \d{2,3})$",
        ]
        .iter()
        .map(|pattern| Regex::new(pattern).expect("the pinned postal regexes compile"))
        .collect()
    })
}

/// Splits combined postal/municipality text as `(municipality, postal_code)`.
fn split_postal_municipality(raw: &str) -> Option<(&str, &str)> {
    for regex in postal_municipality_regexes() {
        let Some(captures) = regex.captures(raw) else {
            continue;
        };
        let municipality = captures.name("municipality")?.as_str();
        let postal_code = captures.name("postalCode")?.as_str();
        return Some((municipality, postal_code));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn street_line(
        street: Option<&str>,
        house_number: Option<&str>,
        kind: Option<HouseNumberKind>,
        orientation_number: Option<&str>,
    ) -> Option<String> {
        AddressGroup {
            street_name: street.map(str::to_owned),
            house_number: house_number.map(str::to_owned),
            house_number_kind: kind,
            orientation_number: orientation_number.map(str::to_owned),
            ..AddressGroup::default()
        }
        .normalized_parts()
        .street_with_number
    }

    #[test]
    fn formats_street_and_house_numbers() {
        assert_eq!(
            street_line(
                Some("  U Lužického semináře  "),
                Some(" 90 "),
                Some(HouseNumberKind::Descriptive),
                Some(" 3 "),
            )
            .as_deref(),
            Some("U Lužického semináře 90/3")
        );
        assert_eq!(
            street_line(None, Some("7"), Some(HouseNumberKind::Descriptive), None).as_deref(),
            Some("č. p. 7")
        );
        assert_eq!(
            street_line(
                Some("Hlavní"),
                Some("8"),
                Some(HouseNumberKind::Evidentiary),
                None,
            )
            .as_deref(),
            Some("Hlavní č. ev. 8")
        );
        assert_eq!(
            street_line(
                None,
                Some("9"),
                Some(HouseNumberKind::Evidentiary),
                Some("10"),
            )
            .as_deref(),
            Some("č. ev. 9/10")
        );
        assert_eq!(
            street_line(
                Some("Neznámá"),
                Some("11"),
                Some(HouseNumberKind::Other("future".to_owned())),
                None,
            )
            .as_deref(),
            Some("Neznámá 11")
        );
        assert_eq!(
            street_line(None, Some("12"), None, None).as_deref(),
            Some("12")
        );
        assert_eq!(
            street_line(Some("Ulice"), None, None, Some("99")).as_deref(),
            Some("Ulice")
        );
        assert_eq!(street_line(None, None, None, Some("99")), None);
        assert_eq!(street_line(Some(" \t"), Some(""), None, None), None);
    }

    #[test]
    fn splits_every_supported_postal_pattern() {
        for (raw, municipality, postal_code) in [
            ("123 45 Praha", Some("Praha"), Some("123 45")),
            ("12345 Praha", Some("Praha"), Some("12345")),
            ("1234 Praha", Some("Praha"), Some("1234")),
            ("12345678 Praha", Some("Praha"), Some("12345678")),
            ("K1A 0B1 Ottawa", Some("Ottawa"), Some("K1A 0B1")),
            ("Praha 12345", Some("Praha"), Some("12345")),
            ("Praha 123 45", Some("Praha"), Some("123 45")),
            ("Praha 12 345", Some("Praha"), Some("12 345")),
            ("Praha 123 456", Some("Praha"), Some("123 456")),
            ("Praha 12 34", Some("Praha"), Some("12 34")),
            ("Praha", Some("Praha"), None),
            ("123 Praha", Some("123 Praha"), None),
            ("K1A 0B1", Some("K1A 0B1"), None),
            ("Praha 1234", Some("Praha 1234"), None),
        ] {
            let parts = AddressGroup {
                municipality: Some(raw.to_owned()),
                ..AddressGroup::default()
            }
            .normalized_parts();
            assert_eq!(
                (parts.municipality, parts.postal_code),
                (
                    municipality.map(str::to_owned),
                    postal_code.map(str::to_owned)
                ),
                "{raw}"
            );
        }
    }

    #[test]
    fn prefers_explicit_postal_code_and_preserves_raw_values() {
        let address = AddressGroup {
            municipality: Some(" 123 45 Praha ".to_owned()),
            postal_code: Some(" 999 99 ".to_owned()),
            country_name: Some("  ".to_owned()),
            ..AddressGroup::default()
        };
        let original = address.clone();
        let parts = address.normalized_parts();
        assert_eq!(parts.municipality.as_deref(), Some("123 45 Praha"));
        assert_eq!(parts.postal_code.as_deref(), Some("999 99"));
        assert_eq!(parts.street_with_number, None);
        assert_eq!(address, original);
    }

    #[test]
    fn debug_is_redacted() {
        let parts = NormalizedAddressParts {
            street_with_number: Some("secret street".to_owned()),
            municipality: Some("secret municipality".to_owned()),
            postal_code: Some("secret postal code".to_owned()),
        };
        let debug = format!("{parts:?}");
        assert!(debug.contains("[REDACTED]"));
        for sentinel in ["secret street", "secret municipality", "secret postal code"] {
            assert!(!debug.contains(sentinel), "{debug}");
        }
    }
}
