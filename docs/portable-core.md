# Portable core (M1)

The default Cargo feature `gtk-ui` preserves the GNOME application entry point.
The `gesetze` library can also be built without GTK, GLib, GIO, libadwaita,
libsoup or GNOME build resources:

```sh
cargo build --locked --no-default-features --lib
cargo test --locked --no-default-features --lib
cargo clippy --locked --no-default-features --lib -- -D warnings
```

The existing parser, SQLite database, document model, reference recognition
and flashcard logic are shared, not copied. Use `Database::open(path)` and
`importer::import_source_bytes(path, slug, bytes)` with explicit paths and
downloaded content. The GTK adapter retains the existing default paths,
network scheduling and resource build. SQLite schema and serialized document
structures are unchanged. State-law checksums remain SHA-256, lowercase hex.
Gettext remains a dependency to preserve translated errors.

The library currently uses feature-gated GTK glue in existing modules; it
does not yet make all reader/navigation operations independent of widgets.
No alternative UI is introduced.

To verify the original UI use the project's GNOME SDK or supported native
environment and run the existing quality checks with default features.
