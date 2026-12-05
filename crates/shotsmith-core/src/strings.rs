//! Text import and export for translators: every localized string in a project as CSV or JSON, and back.
//!
//! Keys are `SCREEN.FIELD` (`today.headline`, `today.subtitle`, `today.badge-1`). CSV has one row per key
//! and one column per locale; JSON is either nested (every locale) or flat (one locale, key to text),
//! the shape most translation tools read.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::edit;
use crate::error::{Error, Result};
use crate::project::{Localized, Project};

/// File format for strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// Comma-separated values with a header row: `key`, then one column per locale.
    Csv,
    /// JSON: `{ "KEY": { "LOCALE": "text" } }`, or `{ "KEY": "text" }` for one locale.
    Json,
}

impl Format {
    /// Parses `csv` or `json`.
    pub fn parse(s: &str) -> Option<Format> {
        match s.to_ascii_lowercase().as_str() {
            "csv" => Some(Format::Csv),
            "json" => Some(Format::Json),
            _ => None,
        }
    }

    /// The format a file name suggests.
    pub fn from_path(p: &std::path::Path) -> Option<Format> {
        p.extension().and_then(|e| e.to_str()).and_then(Format::parse)
    }
}

/// Every localized string with its key, in project order.
pub fn entries(p: &Project) -> Vec<(String, &Localized)> {
    let mut v = Vec::new();
    for s in &p.screens {
        v.push((format!("{}.headline", s.id), &s.headline));
        v.push((format!("{}.subtitle", s.id), &s.subtitle));
        for (k, b) in s.badges.iter().enumerate() {
            v.push((format!("{}.badge-{}", s.id, k + 1), &b.text));
        }
    }
    v
}

/// The string with key `key` (`SCREEN.FIELD`), if the project has one.
pub fn entry_mut<'a>(p: &'a mut Project, key: &str) -> Option<&'a mut Localized> {
    let (id, field) = key.rsplit_once('.')?;
    let s = p.screens.iter_mut().find(|s| s.id == id)?;
    match field {
        "headline" => Some(&mut s.headline),
        "subtitle" => Some(&mut s.subtitle),
        f => {
            let n: usize = f.strip_prefix("badge-")?.parse().ok()?;
            s.badges.get_mut(n.checked_sub(1)?).map(|b| &mut b.text)
        }
    }
}

/// The locales written to a file: the default first, then the others.
fn columns(p: &Project) -> Vec<String> {
    let mut v = vec![p.default_locale.clone()];
    v.extend(p.export_locales().into_iter().filter(|l| *l != p.default_locale));
    v
}

/// What to export.
#[derive(Clone, Debug, Default)]
pub struct ExportFilter {
    /// Only this locale (a flat JSON file, or one text column in CSV after the default locale's).
    pub locale: Option<String>,
    /// Only strings that have no text of their own in some exported locale (or in `locale`).
    pub missing: bool,
}

fn own<'a>(l: &'a Localized, locale: &str) -> Option<&'a str> {
    match l {
        Localized::All(s) => Some(s),
        Localized::ByLocale(m) => m.get(locale).map(String::as_str),
    }
}

/// Writes the project's strings.
pub fn export(p: &Project, format: Format, filter: &ExportFilter) -> Result<String> {
    let mut locales = columns(p);
    if let Some(l) = &filter.locale {
        if !locales.contains(l) {
            return Err(Error::Invalid(format!("locale {l:?} is not in the project (locales: {})", locales.join(", "))));
        }
        locales.retain(|x| x == l || (format == Format::Csv && *x == p.default_locale));
    }
    let wanted = |l: &Localized| !l.is_empty() && (!filter.missing || locales.iter().any(|loc| own(l, loc).is_none()));
    let rows: Vec<(String, &Localized)> = entries(p).into_iter().filter(|(_, l)| wanted(l)).collect();
    Ok(match format {
        Format::Csv => {
            let mut out = String::new();
            let header: Vec<String> = std::iter::once("key".to_string()).chain(locales.iter().cloned()).collect();
            push_csv_row(&mut out, &header);
            for (key, l) in rows {
                let row: Vec<String> = std::iter::once(key).chain(locales.iter().map(|loc| own(l, loc).unwrap_or("").to_string())).collect();
                push_csv_row(&mut out, &row);
            }
            out
        }
        Format::Json => {
            let mut root = Map::new();
            for (key, l) in rows {
                let v = match &filter.locale {
                    Some(loc) => Value::String(own(l, loc).unwrap_or("").to_string()),
                    None => {
                        Value::Object(locales.iter().filter_map(|loc| own(l, loc).map(|s| (loc.clone(), Value::String(s.to_string())))).collect())
                    }
                };
                root.insert(key, v);
            }
            let mut s = serde_json::to_string_pretty(&Value::Object(root)).expect("json");
            s.push('\n');
            s
        }
    })
}

/// What an import changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// Strings set or changed.
    pub changed: usize,
    /// Locales added to the project's `locales` because the file had text for them.
    pub added_locales: Vec<String>,
    /// Keys in the file that match no string in the project.
    pub unknown_keys: Vec<String>,
}

/// Reads strings into the project. Empty cells are skipped (they never delete text). `locale` is required
/// for a flat JSON file and ignored otherwise.
pub fn import(p: &mut Project, data: &str, format: Format, locale: Option<&str>) -> Result<ImportReport> {
    let table: Vec<(String, String, String)> = match format {
        Format::Csv => {
            let rows = parse_csv(data)?;
            let Some((header, body)) = rows.split_first() else { return Ok(ImportReport::default()) };
            if header.first().map(|h| h.trim().to_ascii_lowercase()) != Some("key".into()) || header.len() < 2 {
                return Err(Error::Invalid("the CSV file's first row must be: key, then one column per locale".into()));
            }
            let mut t = Vec::new();
            for row in body {
                let Some(key) = row.first().map(|k| k.trim()).filter(|k| !k.is_empty()) else { continue };
                for (loc, text) in header.iter().skip(1).zip(row.iter().skip(1)) {
                    t.push((key.to_string(), loc.trim().to_string(), text.clone()));
                }
            }
            t
        }
        Format::Json => {
            let v: Value = serde_json::from_str(data).map_err(|e| Error::Invalid(format!("not valid JSON: {e}")))?;
            let Value::Object(root) = v else { return Err(Error::Invalid("the JSON file must be an object of keys".into())) };
            let mut t = Vec::new();
            for (key, v) in root {
                match v {
                    Value::String(s) => {
                        let loc = locale.ok_or_else(|| Error::Invalid("this JSON file has one text per key; say which locale it is".into()))?;
                        t.push((key, loc.to_string(), s));
                    }
                    Value::Object(m) => {
                        for (loc, s) in m {
                            let Value::String(s) = s else { return Err(Error::Invalid(format!("{key}.{loc}: expected a string"))) };
                            t.push((key.clone(), loc, s));
                        }
                    }
                    _ => return Err(Error::Invalid(format!("{key}: expected a string or an object of locale to text"))),
                }
            }
            t
        }
    };
    let mut report = ImportReport::default();
    for (_, loc, _) in &table {
        if !crate::project::valid_locale(loc) {
            return Err(Error::Invalid(format!("{loc:?} is not a valid locale code")));
        }
    }
    for (key, loc, text) in table {
        if text.is_empty() {
            continue;
        }
        if !p.export_locales().contains(&loc) {
            if p.locales.is_empty() {
                p.locales.push(p.default_locale.clone());
            }
            p.locales.push(loc.clone());
            report.added_locales.push(loc.clone());
        }
        let locales = p.export_locales();
        let Some(l) = entry_mut(p, &key) else {
            if !report.unknown_keys.contains(&key) {
                report.unknown_keys.push(key);
            }
            continue;
        };
        if own(l, &loc) != Some(text.as_str()) {
            edit::set_localized(l, &loc, &locales, &text);
            report.changed += 1;
        }
    }
    Ok(report)
}

/// Locales with missing strings and the keys missing in each.
pub fn missing(p: &Project) -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::new();
    for loc in p.export_locales() {
        let keys: Vec<String> = entries(p).into_iter().filter(|(_, l)| !l.is_empty() && own(l, &loc).is_none()).map(|(k, _)| k).collect();
        if !keys.is_empty() {
            out.insert(loc, keys);
        }
    }
    out
}

fn push_csv_row(out: &mut String, cells: &[String]) {
    for (i, c) in cells.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        if c.contains([',', '"', '\n', '\r']) || c.starts_with(' ') || c.ends_with(' ') {
            out.push('"');
            out.push_str(&c.replace('"', "\"\""));
            out.push('"');
        } else {
            out.push_str(c);
        }
    }
    out.push('\n');
}

/// Parses RFC 4180 CSV (quoted fields may contain commas, quotes and newlines). A leading byte order mark is ignored.
fn parse_csv(data: &str) -> Result<Vec<Vec<String>>> {
    let data = data.strip_prefix('\u{feff}').unwrap_or(data);
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = data.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    cell.push('"');
                }
                '"' => quoted = false,
                _ => cell.push(c),
            }
            continue;
        }
        match c {
            '"' if cell.is_empty() => quoted = true,
            ',' => row.push(std::mem::take(&mut cell)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            _ => cell.push(c),
        }
    }
    if quoted {
        return Err(Error::Invalid("the CSV file ends inside a quoted field".into()));
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scaffold::example_project;

    #[test]
    fn csv_round_trips_including_quotes_commas_and_newlines() {
        let mut p = example_project("T");
        p.screens[0].headline = Localized::ByLocale(BTreeMap::from([("en".into(), "Hi, \"you\"\nthere".into()), ("de".into(), "Hallo".into())]));
        let csv = export(&p, Format::Csv, &ExportFilter::default()).unwrap();
        assert!(csv.starts_with("key,en,de\n"), "{csv}");
        assert!(csv.contains("today.headline,\"Hi, \"\"you\"\"\nthere\",Hallo\n"), "{csv}");
        let mut q = example_project("T");
        let r = import(&mut q, &csv, Format::Csv, None).unwrap();
        assert_eq!(q.screens, p.screens);
        assert!(r.changed > 0 && r.unknown_keys.is_empty() && r.added_locales.is_empty());
        assert_eq!(import(&mut q, &csv, Format::Csv, None).unwrap().changed, 0, "a second import changes nothing");
    }

    #[test]
    fn json_nested_and_flat_and_new_locales() {
        let mut p = example_project("T");
        let nested = export(&p, Format::Json, &ExportFilter::default()).unwrap();
        let v: Value = serde_json::from_str(&nested).unwrap();
        assert_eq!(v["activity.headline"]["de"], "Jede ==Bewegung== zählt");
        let flat = export(&p, Format::Json, &ExportFilter { locale: Some("de".into()), missing: false }).unwrap();
        let v: Value = serde_json::from_str(&flat).unwrap();
        assert_eq!(v["today.headline"], "Dein Tag auf einen Blick");
        // A French file adds the locale and fills only what it has.
        let fr = r#"{ "today.headline": "Votre journée", "today.subtitle": "", "nope.headline": "x" }"#;
        assert!(import(&mut p, fr, Format::Json, None).is_err(), "a flat file needs a locale");
        let r = import(&mut p, fr, Format::Json, Some("fr")).unwrap();
        assert_eq!(r, ImportReport { changed: 1, added_locales: vec!["fr".into()], unknown_keys: vec!["nope.headline".into()] });
        assert_eq!(p.screens[0].headline.get("fr", "en"), Some("Votre journée"));
        assert!(p.locales.contains(&"fr".to_string()));
        let m = missing(&p);
        assert!(m["fr"].contains(&"today.subtitle".to_string()) && !m["fr"].contains(&"today.headline".to_string()));
        let only_missing = export(&p, Format::Csv, &ExportFilter { locale: Some("fr".into()), missing: true }).unwrap();
        assert!(only_missing.starts_with("key,en,fr\n") && !only_missing.contains("today.headline,"), "{only_missing}");
        assert!(import(&mut p, "{\"today.headline\": {\"x y\": \"a\"}}", Format::Json, None).is_err());
    }

    #[test]
    fn badge_text_is_exported_and_imported() {
        let mut p = example_project("T");
        // The example's second screen has a badge already; add a second one with one text for all locales.
        p.screens[1].badges.push(crate::project::Badge::new("New", 0.5, 0.1));
        let csv = export(&p, Format::Csv, &ExportFilter::default()).unwrap();
        assert!(csv.contains("activity.badge-1,New,Neu\n") && csv.contains("activity.badge-2,New,New\n"), "{csv}");
        let r = import(&mut p, "key,de\nactivity.badge-2,Neu\nactivity.badge-3,x\n", Format::Csv, None).unwrap();
        assert_eq!(r.changed, 1);
        assert_eq!(r.unknown_keys, vec!["activity.badge-3".to_string()]);
        assert_eq!(p.screens[1].badges[1].text.get("de", "en"), Some("Neu"));
        assert_eq!(p.screens[1].badges[1].text.get("en", "en"), Some("New"));
    }

    #[test]
    fn bad_csv_is_reported() {
        let mut p = example_project("T");
        assert!(import(&mut p, "screen,en\n", Format::Csv, None).is_err());
        assert!(import(&mut p, "key,en\na,\"open", Format::Csv, None).is_err());
        assert_eq!(parse_csv("\u{feff}key,en\r\nx,\"a,b\"\r\n").unwrap(), vec![vec!["key", "en"], vec!["x", "a,b"]]);
    }
}
