use gesetze::{
    db::Database,
    importer::import_xml,
    reader_slice::{bgb_norm, highlight, page},
};
use std::path::PathBuf;

const FIXTURE: &str = r#"<dokumente doknr="BGB" builddate="20260910215507">
<norm doknr="BGB"><metadaten><jurabk>BGB</jurabk><langue>Bürgerliches Gesetzbuch</langue></metadaten></norm>
<norm doknr="BGB433"><metadaten><jurabk>BGB</jurabk><enbez>§ 433</enbez></metadaten><textdaten><text format="XML"><Content><P>(1) Käufer 😀 zahlt.</P><P>(2) Zweiter Absatz.</P></Content></text></textdaten></norm>
<norm doknr="BGB437"><metadaten><jurabk>BGB</jurabk><enbez>§ 437</enbez></metadaten><textdaten><text format="XML"><Content><P>nach § 439 Nacherfüllung</P></Content></text></textdaten></norm>
<norm doknr="BGB439"><metadaten><jurabk>BGB</jurabk><enbez>§ 439</enbez></metadaten><textdaten><text format="XML"><Content><P>Nacherfüllung</P></Content></text></textdaten></norm>
</dokumente>"#;

fn run(xml: &str, real: bool) {
    let dir = std::env::temp_dir().join(format!("lex-m2-{}-{real}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("gesetze.db");
    import_xml(&path, "bgb", xml).unwrap();
    let db = Database::open(&path).unwrap();
    let p = bgb_norm(&db, "§ 433").unwrap();
    assert_eq!(p.blocks.len(), 2);
    assert!(p.links.is_empty());
    let text = &p.blocks[0];
    let byte = text.find("Käufer").unwrap();
    let start = text[..byte].encode_utf16().count();
    let end = start + "Käufer".encode_utf16().count();
    assert!(highlight(&db, p.id, 1, start, end, "stale").is_err());
    assert!(highlight(&db, p.id, 0, start, end, text).is_err());
    assert!(highlight(&db, p.id, 1, start, start, text).is_err());
    let p2 = highlight(&db, p.id, 1, start, end, text).unwrap();
    assert_eq!(p2.annotations[0].quote, "Käufer");
    assert_eq!(p2.annotations[0].paragraph, 1);
    if !real {
        let emoji = text[..text.find('😀').unwrap()].encode_utf16().count();
        assert!(highlight(&db, p.id, 1, emoji + 1, emoji + 2, text).is_err());
        let mark = highlight(&db, p.id, 1, emoji, emoji + 2, text).unwrap();
        assert!(mark
            .annotations
            .iter()
            .any(|a| a.quote == "😀" && a.end - a.start == 1));
    }
    let refs = bgb_norm(&db, "§ 437").unwrap();
    let link = refs.links.iter().find(|r| r.label == "§ 439").unwrap();
    assert!(page(&db, link.target_id)
        .unwrap()
        .title
        .starts_with("§ 439"));
    drop(db);
    let db = Database::open(&path).unwrap();
    assert_eq!(
        db.annotations_for_norm("bgb", "§ 433").unwrap()[0],
        p2.annotations[0]
    );
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn fixture_slice() {
    run(FIXTURE, false);
}

#[test]
#[ignore = "requires original BGB XML in GESETZE_BGB_XML"]
fn actual_bgb_slice() {
    let path = PathBuf::from(std::env::var_os("GESETZE_BGB_XML").expect("BGB XML path"));
    run(&std::fs::read_to_string(path).unwrap(), true);
}
