//! What the client covers, by family, read from the built-in endpoint list. Offline:
//! `cargo run --example showcase`.

use std::collections::BTreeMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let endpoints = noaa::endpoints()?;
    let mut families: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for endpoint in &endpoints {
        let family = endpoint.id.split('.').next().unwrap_or(&endpoint.id);
        families.entry(family).or_default().push(&endpoint.id);
    }
    println!("{} NOAA endpoints", endpoints.len());
    println!("{:<9} {:>5}  example", "family", "count");
    for (family, ids) in &families {
        println!(
            "{family:<9} {:>5}  {}",
            ids.len(),
            ids.first().unwrap_or(&"")
        );
    }
    Ok(())
}
