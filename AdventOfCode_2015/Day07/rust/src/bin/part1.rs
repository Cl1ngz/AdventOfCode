use anyhow::{Context, Ok, Result};
use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};
fn main() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../input.txt");
    let file = File::open(&path).with_context(|| format!("opening {}", path.display()))?;

    Ok(())
}
