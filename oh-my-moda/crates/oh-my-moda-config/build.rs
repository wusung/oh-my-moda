//! 把內建供應商型錄快照壓縮進執行檔（REQ-325、SA-369）。

use std::io::Write;
use std::path::PathBuf;

const SOURCE: &str = "data/provider-catalog/catalog.jsonl";

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed={SOURCE}");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").ok_or_else(|| std::io::Error::other("OUT_DIR is not set"))?);
    let file = std::fs::File::create(out.join("provider-catalog.gz"))?;
    let mut encoder = flate2::write::GzEncoder::new(file, flate2::Compression::best());
    encoder.write_all(&std::fs::read(SOURCE)?)?;
    encoder.finish()?;
    Ok(())
}
