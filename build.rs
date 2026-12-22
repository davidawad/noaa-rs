use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").ok_or("manifest dir missing")?);
    let directory = root.join("endpoints.d");
    let mut files = fs::read_dir(&directory)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    files.retain(|path| {
        path.extension()
            .is_some_and(|extension| extension == "json")
    });
    files.sort();
    let mut fragments = Vec::with_capacity(files.len());
    for path in files {
        println!("cargo:rerun-if-changed={}", path.display());
        let contents = fs::read_to_string(path)?;
        let fragment = contents
            .trim()
            .strip_prefix('[')
            .and_then(|contents| contents.strip_suffix(']'))
            .ok_or_else(|| std::io::Error::other("family endpoint file is not a JSON array"))?;
        fragments.push(fragment.trim().to_owned());
    }
    let output = PathBuf::from(std::env::var_os("OUT_DIR").ok_or("OUT_DIR missing")?);
    fs::write(
        output.join("endpoints.json"),
        format!("[\n{}\n]\n", fragments.join(",\n")),
    )?;
    Ok(())
}
