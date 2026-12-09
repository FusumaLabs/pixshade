#!/usr/bin/env nu
# Writes crates/pixshade/src/enum_ids.rs: one enum variant per generator (`Generator`) and per post effect (`Effect`), from the
# catalogue (`pixshade list --json`). Run it after adding or removing a shader: `just enums`. A test in src/typed.rs fails
# while the file is stale.

# `neon_grid` -> `NeonGrid`.
export def pascal [id: string] {
    $id | split row "_" | each {|w| $w | str capitalize } | str join
}

# A doc line safe for rustdoc (no stray links or tags).
export def doc [text: string] {
    $text | str replace --all "\\" "\\\\" | str replace --all "[" "\\[" | str replace --all "]" "\\]" | str replace --all "<" "\\<" | str replace --all ">" "\\>" | str replace --all "\"" "\\\""
}

# The cargo feature of the shader's family, as an attribute: a family left out takes its variants with it.
def feature [r: record] {
    let f = ({
        "Cyberpunk": cyberpunk, "Material 3": material3, "Matrix": matrix, "Retro terminals": retro, "Pixel art": pixel
        "Cosmic & nature": nature, "Ghostty": ghostty, "Ghibli": ghibli, "DMT Hyperspace": dmt
    } | get $r.family)
    $"#[cfg\(feature = \"($f)\"\)]\n        "
}

def one [name: string, what: string, rows: list] {
    let n = ($rows | length)
    let upper = ($name | str upcase)
    let variants = ($rows | each {|r| $"    #[doc = \"(doc $r.desc)\"]\n    (feature $r)(pascal $r.id)," } | str join "\n")
    let all = ($rows | each {|r| $"        (feature $r)Self::(pascal $r.id)," } | str join "\n")
    let ids = ($rows | each {|r| $"        (feature $r)\"($r.id)\"," } | str join "\n")
    [
        $"/// ($what), one variant per catalogued shader: pick one instead of naming it by a string."
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]"
        "#[non_exhaustive]"
        $"pub enum ($name) {"
        $variants
        "}"
        ""
        $"impl ($name) {"
        $"    /// Every one, in catalogue order."
        $"    pub const ALL: &[Self] = &["
        $all
        "    ];"
        ""
        "    /// The id the catalogue and chains name it by."
        "    #[must_use]"
        "    pub const fn id(self) -> &'static str {"
        $"        ($upper)_IDS[self as usize]"
        "    }"
        "}"
        ""
        $"const ($upper)_IDS: &[&str] = &["
        $ids
        "];"
        ""
    ] | str join "\n"
}

# A file that compiles whatever the catalogue is, so the CLI that lists it can be built while the real one is missing or stale.
const STUB = "// Placeholder while `just enums` runs.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum Generator { Placeholder }\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum Effect { Placeholder }\nimpl Generator { pub const ALL: &[Self] = &[Self::Placeholder]; pub const fn id(self) -> &'static str { \"\" } }\nimpl Effect { pub const ALL: &[Self] = &[Self::Placeholder]; pub const fn id(self) -> &'static str { \"\" } }\n"

def main [] {
    let root = ($env.FILE_PWD | path dirname)
    let file = ($root | path join crates pixshade src enum_ids.rs)
    let keep = (if ($file | path exists) { open --raw $file } else { "" })
    $STUB | save --force $file
    let rows = try {
        ^cargo run --quiet --release --manifest-path ($root | path join Cargo.toml) -p pixshade-cli -- list --json | from json
    } catch {|e|
        $keep | save --force $file
        error make --unspanned {msg: $"could not list the catalogue: ($e.msg)"}
    }
    let head = "// The generated typed catalogue. Do not edit: `just enums` writes it from the catalogue.\n\n"
    let body = [
        (one Generator "A background generator" ($rows | where kind == gen))
        (one Effect "A post effect" ($rows | where kind == post))
    ] | str join "\n"
    $head + $body | save --force $file
}
