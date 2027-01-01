#!/usr/bin/env python3
"""Build a RustSite schema 1 archive from an isolated staging directory."""
import argparse
import gzip
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import tempfile
import zipfile


def portal_entry(raw):
    """Use the Vue portal for the current Host, never the build-time site snapshot."""
    begin = b"<!--DNSR1_STATIC_PORTAL_BEGIN-->"
    end = b"<!--DNSR1_STATIC_PORTAL_END-->"
    if begin not in raw and end not in raw:
        return raw
    flag = b"window.__DNSR1_STATIC_PORTAL_ONLY__ = "
    if raw.count(begin) != 1 or raw.count(end) != 1 or raw.count(flag) != 1:
        raise ValueError("unexpected portal cache markers")
    head, tail = raw.split(begin)
    if end not in tail or flag not in head:
        raise ValueError("invalid portal cache ordering")
    return head.replace(flag, flag + b"false && ") + tail.split(end)[1]


def local_background(raw):
    # The original login and portal templates load stock photos before fetching site settings.
    return re.sub(rb"https://images\.unsplash\.com/photo-(?:1451187580459-43490279c0fa|1558494949-ef010cbdcc31)"
                  rb"\?auto=format&fit=crop&w=1[68]00&q=80", b"/static/rustdns-network.svg", raw)


def unique(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("duplicate manifest key")
    return result


def read_manifest(path):
    if path.stat().st_size > 8192:
        raise ValueError("manifest exceeds 8 KiB")
    raw = path.read_bytes()
    obj = json.loads(raw.decode("utf-8"), object_pairs_hook=unique)
    # Pin this release's full contract, including JSON types and unknown fields.
    expected = json.loads(CONTRACT)
    if json.dumps(obj, sort_keys=True) != json.dumps(expected, sort_keys=True):
        raise ValueError("invalid RustDNS 0.1.22 RustSite manifest")
    return raw


def assets(root, prefix="public"):
    for path in sorted(root.iterdir()):
        name = path.name.lower()
        if path.is_symlink() or name.startswith(".") or name.endswith((".key", ".pem", ".key.gz", ".pem.gz")):
            continue
        base = name[:-3] if name.endswith(".gz") else name
        if prefix == "public" and base in {
            "robots.txt", "llms.txt", "tasks.html", "talent", "whiteyun-pages"
        }:
            continue
        if "\\" in name or ":" in name or any(ord(c) < 32 for c in name):
            raise ValueError("unsafe public asset path")
        target = prefix + "/" + path.name
        if path.is_dir():
            yield from assets(path, target)
        elif path.is_file():
            yield target, path
        else:
            raise ValueError("non-regular public asset")


def retain_scripts(previous, current, directory):
    # The released HTML has no missing-chunk handler. Keep its exact scripts
    # until that version falls outside the supported upgrade window.
    digest = "ebb69d2d4000f9a8e6ff9e49c4cd692968245b94266835364947cfefca8842f7"
    if previous.is_symlink() or hashlib.sha256(previous.read_bytes()).hexdigest() != digest:
        raise ValueError("unexpected RustDNS 0.1.21 archive")
    with zipfile.ZipFile(previous) as old:
        for name in old.namelist():
            if not re.fullmatch(r"public/static/js/[a-zA-Z0-9._~-]+\.[0-9a-f]{8}\.js", name):
                continue
            raw = old.read(name)
            if name in current:
                if local_background(current[name].read_bytes()) != raw:
                    raise ValueError("conflicting script content: " + name)
                continue
            target = directory / Path(name).name
            target.write_bytes(raw)
            current[name] = target


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("previous", "manifest", "binary", "public-dir", "license", "notices", "output"):
        parser.add_argument("--" + key, required=True, type=Path)
    args = parser.parse_args()
    files = {"rustdns": args.binary, "LICENSE": args.license, "THIRD_PARTY_NOTICES.md": args.notices}
    for path in [args.manifest, *files.values()]:
        if path.is_symlink() or not path.is_file() or path.name.startswith(".") or path.suffix.lower() in {".pem", ".key"}:
            parser.error("invalid input file")
    manifest = read_manifest(args.manifest)
    with args.binary.open("rb") as stream:
        if stream.read(4) != b"\x7fELF":
            parser.error("rustdns must be ELF")
    root, output = args.public_dir, args.output
    if root.is_symlink() or not root.is_dir() or output.is_symlink():
        parser.error("invalid staging or output path")
    if root.resolve() in output.resolve().parents or output.resolve() in {
            path.resolve() for path in [args.manifest, *files.values()]}:
        parser.error("output overlaps inputs")
    files["public/static/rustdns-network.svg"] = Path(__file__).with_name("network.svg")
    for target, path in assets(root):
        files[target] = path
        if len(files) + 2 > 5000:
            parser.error("more than 5000 ZIP entries")
    with tempfile.TemporaryDirectory(dir=output.parent) as tmp:
        retain_scripts(args.previous, files, Path(tmp))
        if len(files) + 2 > 5000:
            parser.error("more than 5000 ZIP entries")
        staged = Path(tmp) / "release.zip"
        with zipfile.ZipFile(staged, "w", zipfile.ZIP_DEFLATED) as archive:
            archive.writestr("rustsite.json", manifest)
            archive.writestr("public/", b"")
            for name, path in files.items():
                entry = zipfile.ZipInfo(name)
                entry.create_system = 3
                entry.external_attr = (0o100755 if name == "rustdns" else 0o100644) << 16
                entry.compress_type = zipfile.ZIP_DEFLATED
                if name in {"public/index.html", "public/index.html.gz"} and "public/index.html" in files:
                    html = portal_entry(files["public/index.html"].read_bytes())
                    archive.writestr(entry, gzip.compress(html, mtime=0) if name.endswith(".gz") else html)
                    continue
                if name.startswith("public/static/js/") and name.endswith((".js", ".js.gz")):
                    js = files.get(name.removesuffix(".gz"))
                    if js:
                        raw = js.read_bytes()
                        local = local_background(raw)
                        if local != raw:
                            archive.writestr(entry, gzip.compress(local, mtime=0) if name.endswith(".gz") else local)
                            continue
                with path.open("rb") as src, archive.open(entry, "w") as dst:
                    shutil.copyfileobj(src, dst)
            total = sum(i.file_size for i in archive.infolist())
        digest = hashlib.sha256()
        with staged.open("rb") as stream:
            for chunk in iter(lambda: stream.read(1048576), b""):
                digest.update(chunk)
        os.replace(staged, output)
    print(f"files={len(files)+1} bytes={total} zip_bytes={output.stat().st_size} sha256={digest.hexdigest()}")


CONTRACT = """
{
  "entry": "rustdns",
  "version": "0.1.22",
  "health": "/ready",
  "app": {
    "schema": 1,
    "id": "rustdns",
    "name": "RustDNS",
    "minManager": "3.3.0",
    "update": {"mode": "smooth", "from": "0.1.21", "drainSeconds": 60},
    "access": "website",
    "originEnv": "RUSTDNS_ORIGIN",
    "mysql": {
      "host": "RUSTDNS_DB_HOST",
      "port": "RUSTDNS_DB_PORT",
      "name": "RUSTDNS_DB_NAME",
      "user": "RUSTDNS_DB_USER",
      "password": "RUSTDNS_DB_PASSWORD"
    },
    "fields": [
      {"env": "RUSTDNS_ADMIN_USERNAME", "label": "管理员账号", "type": "text", "firstBoot": true},
      {"env": "RUSTDNS_ADMIN_EMAIL", "label": "管理员邮箱", "type": "email", "firstBoot": true},
      {"env": "RUSTDNS_ADMIN_PASSWORD", "label": "登录密码", "type": "password", "firstBoot": true}
    ],
    "adminPath": "/login"
  }
}
"""

if __name__ == "__main__":
    main()
