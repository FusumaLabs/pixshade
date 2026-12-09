//! `pixshade list`: the catalogue, filtered, as text, ids or JSON.

use pixshade::{Family, Info, Kind, catalog, groups, presets};

/// What to show.
pub struct Filter {
    /// Part of a family name.
    pub family: Option<String>,
    /// Only generators or only post effects.
    pub kind: Option<Kind>,
    /// Part of a gallery group name.
    pub group: Option<String>,
}

fn json(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn has(hay: &str, needle: &Option<String>) -> bool {
    needle
        .as_ref()
        .is_none_or(|n| hay.to_lowercase().contains(&n.to_lowercase()))
}

/// The shaders that pass the filter, in catalogue order.
pub fn select(f: &Filter) -> Vec<&'static Info> {
    catalog()
        .iter()
        .filter(|s| has(s.family.name(), &f.family))
        .filter(|s| f.kind.is_none_or(|k| s.kind == k))
        .filter(|s| f.group.is_none() || groups::group(s).is_some_and(|g| has(g, &f.group)))
        .collect()
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Generator => "gen",
        Kind::Post => "post",
    }
}

/// Print the shaders as a table grouped by family.
pub fn print_table(shaders: &[&Info]) {
    for family in Family::ALL {
        let of: Vec<_> = shaders.iter().filter(|s| s.family == family).collect();
        if of.is_empty() {
            continue;
        }
        println!("{}", family.name());
        for s in of {
            println!("  {:<4} {:<26} {}", kind_name(s.kind), s.id, s.desc);
        }
    }
}

/// Print one id per line.
pub fn print_ids(shaders: &[&Info]) {
    for s in shaders {
        println!("{}", s.id);
    }
}

/// Print a JSON array of `{id, name, family, kind, group, desc}`.
pub fn print_json(shaders: &[&Info]) {
    let rows: Vec<String> = shaders
        .iter()
        .map(|s| {
            format!(
                "{{\"id\":{},\"name\":{},\"family\":{},\"kind\":{},\"group\":{},\"desc\":{}}}",
                json(s.id),
                json(s.name),
                json(s.family.name()),
                json(kind_name(s.kind)),
                groups::group(s).map_or("null".to_string(), json),
                json(s.desc)
            )
        })
        .collect();
    println!("[{}]", rows.join(",\n "));
}

/// Print the presets: id, chain, description.
pub fn print_presets() {
    for p in presets::all() {
        println!("{:<26} {:<44} {}", p.id, p.to_chain().text(), p.desc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_combine() {
        let all = select(&Filter {
            family: None,
            kind: None,
            group: None,
        });
        assert_eq!(all.len(), catalog().len());
        let gens = select(&Filter {
            family: Some("legend".into()),
            kind: Some(Kind::Generator),
            group: None,
        });
        assert!(
            !gens.is_empty()
                && gens
                    .iter()
                    .all(|s| s.is_generator() && s.family.name().contains("Legend"))
        );
        let none = select(&Filter {
            family: Some("no such family".into()),
            kind: None,
            group: None,
        });
        assert!(none.is_empty());
    }

    #[test]
    fn json_escapes_quotes_backslashes_and_controls() {
        assert_eq!(json("a\"b\\c\n\u{1}"), "\"a\\\"b\\\\c\\n\\u0001\"");
    }
}
