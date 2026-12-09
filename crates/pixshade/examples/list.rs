//! Prints the catalogue, a family at a time: `cargo run --example list`.

use pixshade::{Family, Kind, of_family, presets};

fn main() {
    for family in Family::ALL {
        println!("{}", family.name());
        for s in of_family(family) {
            let kind = match s.kind {
                Kind::Generator => "gen ",
                Kind::Post => "post",
            };
            println!("  {kind} {:<24} {}", s.id, s.desc);
        }
    }
    println!("Presets");
    for p in presets::all() {
        println!("  {:<24} {}", p.id, p.to_chain().text());
    }
}
