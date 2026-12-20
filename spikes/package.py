"""Create and verify an archive from a successful native build (stdlib only)."""
import argparse
import hashlib
import pathlib
import platform
import shutil
import subprocess
import tarfile
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument("kind", choices=("tauri", "gpui"))
parser.add_argument("target", choices=("linux-x64", "windows-x64", "macos-arm64"))
parser.add_argument("target_dir", type=pathlib.Path)
parser.add_argument("output", type=pathlib.Path)
args = parser.parse_args()
windows = args.target == "windows-x64"
suffix = ".exe" if windows else ""
name = f"lex-{args.kind}-{args.target}"
exe = f"lex-{args.kind}-spike{suffix}"
args.output.mkdir(parents=True, exist_ok=True)
stage = args.output / name
stage.mkdir(exist_ok=False)
debug = args.target_dir / "debug"
shutil.copy2(debug / exe, stage / exe)
fixture = ROOT / "spikes/fixtures/bgb-reader.xml"
shutil.copy2(fixture, stage / fixture.name)
for path in ("COPYING", "COPYING.LESSER", "spikes/M2.1-ACCEPTANCE.md", "spikes/fixtures/SOURCE.md"):
    shutil.copy2(ROOT / path, stage / pathlib.Path(path).name)
if args.kind == "gpui":
    for path in (ROOT / "spikes/gpui/vendor/xattr").glob("LICENSE-*"):
        shutil.copy2(path, stage / ("xattr-" + path.name))
subprocess.run([str((debug / "examples" / ("import_bgb" + suffix)).resolve()),
                str((stage / "reader.db").resolve()), str(fixture)], check=True)
# Ensure the package contains a complete, unannotated SQLite file.
import sqlite3
with sqlite3.connect(stage / "reader.db") as db:
    assert db.execute("PRAGMA integrity_check").fetchone() == ("ok",)
    db.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    db.execute("PRAGMA journal_mode=DELETE")
    assert db.execute("SELECT enbez FROM norms WHERE enbez IS NOT NULL ORDER BY enbez").fetchall() == [("§ 433",), ("§ 437",), ("§ 439",)]
    assert db.execute("SELECT COUNT(*) FROM annotations").fetchone() == (0,)
db.close()
for sidecar in stage.glob("reader.db-*"):
    assert sidecar.stat().st_size == 0, f"unexpected database sidecar {sidecar}"
    sidecar.unlink()
# Validate actual binary header, not just the runner label.
data = (stage / exe).read_bytes()
if windows:
    offset = int.from_bytes(data[60:64], "little")
    assert data[:2] == b"MZ" and data[offset:offset+6] == b"PE\0\0\x64\x86"
elif args.target == "linux-x64":
    assert data[:5] == b"\x7fELF\x02" and data[18:20] == b"\x3e\x00"
else:
    assert data[:8] == b"\xcf\xfa\xed\xfe\x0c\x00\x00\x01"
    subprocess.run(["codesign", "--force", "--sign", "-", str(stage / exe)], check=True)
    subprocess.run(["codesign", "--verify", str(stage / exe)], check=True)
commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
rust = subprocess.check_output(["rustc", "-Vv"], text=True)
(stage / "BUILD.txt").write_text(
    f"Commit: {commit}\nSource: https://github.com/urlmic/gnome-lex/tree/{commit}\n"
    f"Target: {args.target}\nRunner: {platform.platform()}\nProfile: dev, debug info disabled\n{rust}",
    encoding="utf-8")
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
(stage / "SHA256SUMS").write_text("".join(
    f"{digest(f)}  {f.name}\n" for f in sorted(stage.iterdir()) if f.is_file()),
    encoding="utf-8")
archive = args.output / (name + (".zip" if windows else ".tar.gz"))
expected = {f"{name}/{f.name}" for f in stage.iterdir() if f.is_file()}
if windows:
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as z:
        for f in stage.iterdir():
            z.write(f, f"{name}/{f.name}")
    with zipfile.ZipFile(archive) as z:
        assert set(z.namelist()) == expected and z.testzip() is None
else:
    with tarfile.open(archive, "w:gz") as t:
        for f in stage.iterdir():
            t.add(f, arcname=f"{name}/{f.name}")
    with tarfile.open(archive) as t:
        assert set(t.getnames()) == expected
        assert t.getmember(f"{name}/{exe}").mode & 0o111
        for member in t.getmembers():
            assert hashlib.sha256(t.extractfile(member).read()).hexdigest() == digest(stage / pathlib.Path(member.name).name)
print(f"Verified {archive}: {archive.stat().st_size} bytes, SHA-256 {digest(archive)}")
