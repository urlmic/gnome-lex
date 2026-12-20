use gesetze::importer::import_xml;
use std::path::Path;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() != 3 {
        return Err("usage: import_bgb DB XML".into());
    }
    if Path::new(&args[1]).exists() {
        return Err("choose a new database path".into());
    }
    import_xml(
        Path::new(&args[1]),
        "bgb",
        &std::fs::read_to_string(&args[2])?,
    )?;
    Ok(())
}
