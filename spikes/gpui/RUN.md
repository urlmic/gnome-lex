# M2 gpui reader experiment

Independent executable; no change to the GTK application or SQLite schema.
Use a disposable copy of an existing M1 database (close GTK before copying,
including WAL state), or create one from the official BGB XML:

    cargo run --locked --no-default-features --example import_bgb -- /tmp/lex-m2.db /path/to/bgb.xml
    cargo run --locked --manifest-path spikes/gpui/Cargo.toml -- /tmp/lex-m2.db

Acceptance sequence: open § 433 (two text blocks); select text in one block
and save a highlight; verify the saved quote in the list; restart and verify
it persists; open § 437 and follow its actual § 439 reference; return.
§ 433 has no explicit citations in the official BGB text.

The common reader adapter uses the existing database, normative text flattening
and reference recognition. Selection is a UTF-16 range mapped to the existing
one-based block and Unicode scalar offsets. This is a plain-text block reader:
inline style, footnotes, tables, inline highlight rendering, multi-block
selection, internal paragraph jumps and the remaining GTK features are not
implemented. Resolvable references are shown as separate buttons, not inline.
No runtime downloads or change to the installed law are performed.

Core tests:

    cargo test --locked --no-default-features
    GESETZE_BGB_XML=/path/to/bgb.xml cargo test --locked --no-default-features --test reader_slice -- --ignored

Native Linux build prerequisites are specified in the branch-specific workflow.

GPUI 0.2.2 pulls xattr 0.2.3 through gpui_http_client and zed-async-tar.
Current libc no longer exposes ENOATTR on Linux/Android; ENODATA is the
same errno. The temporary, vendored two-cfg correction preserves the old
crate API and licenses. Remove the patch after upgrading that dependency chain.

For CI-built test packages and identical platform acceptance, see [M2.1](../M2.1-ACCEPTANCE.md).
