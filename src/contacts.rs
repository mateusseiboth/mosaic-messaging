//! Names for phone numbers, from the People app's contacts
//! (~/.local/share/mosaic/contacts.json, read only).

use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
struct File {
    #[serde(default)]
    contacts: Vec<Contact>,
}

#[derive(Debug, Default, Deserialize)]
struct Contact {
    #[serde(default)]
    first_name: String,
    #[serde(default)]
    last_name: String,
    #[serde(default)]
    company: String,
    #[serde(default)]
    phones: Vec<Phone>,
}

#[derive(Debug, Default, Deserialize)]
struct Phone {
    #[serde(default)]
    number: String,
}

/// A number and the name to show for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub digits: String,
    pub name: String,
}

/// Only the digits: "(67) 99988-1234" → "67999881234".
pub fn only_digits(number: &str) -> String {
    number.chars().filter(char::is_ascii_digit).collect()
}

/// Same phone number? Compares the last 8 to 11 digits, so a number with or
/// without country and area code still matches; short numbers must be equal.
pub fn is_same_number(a: &str, b: &str) -> bool {
    let (a, b) = (only_digits(a), only_digits(b));
    let shortest = a.len().min(b.len());
    if shortest < 8 {
        return !a.is_empty() && a == b;
    }
    let tail = shortest.min(11);
    a[a.len() - tail..] == b[b.len() - tail..]
}

/// The contacts file as (number, name) entries; empty when unreadable.
pub fn parse(text: &str) -> Vec<Entry> {
    let file: File = serde_json::from_str(text).unwrap_or_default();
    file.contacts.iter().flat_map(|c| entries_of(c)).collect()
}

fn entries_of(contact: &Contact) -> Vec<Entry> {
    let name = display_name(contact);
    contact.phones.iter().map(|p| Entry { digits: only_digits(&p.number), name: name.clone() }).collect()
}

fn display_name(contact: &Contact) -> String {
    let full = format!("{} {}", contact.first_name.trim(), contact.last_name.trim()).trim().to_string();
    if full.is_empty() { contact.company.trim().to_string() } else { full }
}

/// The name for `number`, if a contact has it.
pub fn find_name(entries: &[Entry], number: &str) -> Option<String> {
    entries.iter().find(|e| is_same_number(&e.digits, number)).map(|e| e.name.clone()).filter(|n| !n.is_empty())
}

/// ~/.local/share/mosaic/contacts.json, read fresh (People may have changed it).
pub fn load() -> Vec<Entry> {
    let data = std::env::var("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share"));
    std::fs::read_to_string(data.join("mosaic/contacts.json")).map(|t| parse(&t)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"version":1,"contacts":[
        {"id":"1","first_name":"Ana","last_name":"Souza","company":"","phones":[{"kind":"celular","number":"(67) 99988-1234"}],"emails":[]},
        {"id":"2","first_name":"","last_name":"","company":"Padaria Central","phones":[{"kind":"comercial","number":"3321-0000"}]},
        {"id":"3","first_name":"Rui","last_name":"","phones":[]}
    ]}"#;

    #[test]
    fn only_digits_drops_everything_else() {
        assert_eq!(only_digits("+55 (67) 99988-1234"), "5567999881234");
    }

    #[test]
    fn numbers_match_with_or_without_country_and_area_code() {
        assert!(is_same_number("+5567999881234", "(67) 99988-1234"));
        assert!(is_same_number("999881234", "67999881234"));
        assert!(!is_same_number("67999881234", "67999881235"));
    }

    #[test]
    fn short_numbers_must_be_equal() {
        assert!(is_same_number("190", "190"));
        assert!(!is_same_number("190", "1190"));
        assert!(!is_same_number("", ""));
    }

    #[test]
    fn find_name_uses_the_contact_name_or_the_company() {
        let entries = parse(SAMPLE);
        assert_eq!(find_name(&entries, "+55 67 99988 1234"), Some("Ana Souza".into()));
        assert_eq!(find_name(&entries, "33210000"), Some("Padaria Central".into()));
        assert_eq!(find_name(&entries, "11 4004-0000"), None);
    }

    #[test]
    fn an_unreadable_file_has_no_contacts() {
        assert!(parse("not json").is_empty());
    }
}
