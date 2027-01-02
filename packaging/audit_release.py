#!/usr/bin/env python3
"""Offline review of a source snapshot and of licenses in a RustSite build.
Run from the audited source root. No package scripts, extraction or network.
"""
import argparse
import collections
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def allowed(name):
    if name == 'crates/rustdns-adapters/build.rs' or re.fullmatch(
            r'crates/rustdns-adapters/plugins/(?:LICENSE|ACME_LICENSE|(?:Dns|Cert|Deploy)(?:Interface|Helper)\.php|'
            r'bridge\.php|(?:dns|deploy|client|acme|cert)/[A-Za-z0-9_]+\.php)', name):
        return True
    if name in {'tools/smooth_acceptance.py', '.github/workflows/candidate.yml', 'packaging/build.sh', '.gitignore', 'LICENSE', 'README.md', 'Cargo.toml', 'Cargo.lock'}:
        return True
    if re.fullmatch(r'frontend/(?:package(?:-lock)?\.json|(?:babel|vue)\.config\.js|'
                    r'(?:src|public)/(?:[\w.-]+/)*[\w.-]+\.(?:js|vue|json|html|css|scss|svg|png|txt|md|yml))', name):
        return not any(part.startswith('.') for part in Path(name).parts)
    if re.fullmatch(r'frontend/demo/[\w-]+\.(?:js|mjs|json|php|md)', name):
        return True
    if re.fullmatch(r'crates/rustdns-[a-z]+/(Cargo\.toml|(?:src|tests)/[\w/]+\.rs|migrations/\d+_\w+\.sql)', name):
        return True
    if re.fullmatch(r'docs/(?:[\w-]+\.md|images/[\w-]+\.png|contact/wechat-feedback\.jpg)', name):
        return True
    return bool(re.fullmatch(
        r'packaging/(?:THIRD_PARTY_NOTICES\.md|rustsite\.json|network\.svg|package_zip\.py|'
        r'\w+_acceptance\.py|audit_release\.py|wave5_browser\.cjs|migration/[\w/-]+\.(?:py|md|sql|sh))', name))


SECRET = re.compile(rb'-----BEGIN (?:OPENSSH |EC |RSA |ENCRYPTED )?PRIVATE KEY-----|'
                    rb'(?:gh[pousr]_|github_pat_)[a-zA-Z0-9_]{30,}|AKIA[A-Z0-9]{16}|'
                    rb'(?:mysql|rediss?)://[^\s/:]+:[^\s@]+@|'
                    rb'(?i:(?:api[_-]?key|access[_-]?token|password|secret)["\x27]?\s*[:=]\s*["\x27][a-zA-Z0-9+/=_-]{24,}["\x27])')
URL = re.compile(rb'https?://([a-zA-Z0-9.-]+)')
PROHIBITED = re.compile(rb'(?i)rediss?://|(?:license|licensing|risk|saas|cdnfly)\.[\w.-]+\.(?:com|net|cn)\b')
LEGAL = re.compile(r'^(?:licen[cs]e|notice|copyright|copying|unlicense|authors|patents|ofl)(?:$|[-_. ])', re.I)


def scan(files, report, public=False):
    urls = collections.defaultdict(set)
    for name, path in files:
        if path.is_symlink() or not path.is_file() or (not public and not allowed(name)):
            report['errors'].append('unexpected path: ' + name)
            continue
        if public and (name.endswith(('.map', '.key', '.pem', '.sql', '.env', '.java', '.jar')) or
                       any(p.startswith('.') for p in Path(name).parts)):
            report['errors'].append('private asset: ' + name)
        raw = path.read_bytes()
        manifest = report['assets' if public else 'source']
        manifest[name] = digest(raw)
        if public and name.endswith('.gz'):
            import gzip
            origin = path.with_suffix('')
            if not origin.is_file() or origin.is_symlink() or gzip.decompress(raw) != origin.read_bytes():
                report['errors'].append('gzip mismatch: ' + name)
            continue
        if public and path.suffix not in {'.js', '.css', '.svg', '.html', '.txt', '.json', '.md'}:
            continue
        if SECRET.search(raw):
            report['errors'].append('credential pattern: ' + name)
        if PROHIBITED.search(raw):
            report['errors'].append('restricted endpoint: ' + name)
        if name == 'Cargo.lock' and re.search(rb'^name = "(?:redis|deadpool-redis|bb8-redis|fred)"', raw, re.M):
            report['errors'].append('unexpected cache dependency')
        if name.endswith('/features.rs') and not public:
            for field in ('redis_cache', 'commercial_license', 'pro_cdn_saas', 'pro_risk_saas'):
                if (field + ': false').encode() not in raw:
                    report['errors'].append('default flag: ' + field)
        if name.endswith(('.js', '.html', '.rs', '.sql', '.py', '.php', '.json', '.toml', '.sh', '.cjs', '.mjs', '.vue', '.scss')):
            for host in URL.findall(raw):
                urls[host.decode().lower()].add(name)
    report['asset_hosts' if public else 'source_hosts'] = {k: sorted(v) for k, v in urls.items()}


def cargo_packages():
    # Resolve the selected target only. Include build tools conservatively.
    tree = subprocess.check_output(['cargo', 'tree', '--offline', '--locked', '-p', 'rustdns-app',
                                    '-e', 'normal,build', '--prefix', 'none', '--format', '{p}'], text=True)
    home = Path(os.environ.get('CARGO_HOME', Path.home() / '.cargo'))
    lock = Path('Cargo.lock').read_text()
    hashes = {}
    for block in lock.split('[[package]]')[1:]:
        fields = dict(re.findall(r'^(name|version|checksum|source) = "([^"]+)"', block, re.M))
        if fields.get('source') == 'registry+https://github.com/rust-lang/crates.io-index':
            hashes[(fields['name'], fields['version'])] = fields['checksum']
    for name, version in sorted(set(re.findall(r'^([\w-]+) v([\w.+-]+)', tree, re.M))):
        if name.startswith('rustdns-') and Path('crates', name, 'Cargo.toml').exists():
            continue
        key = name + '-' + version
        matches = list((home / 'registry/src').glob('*/' + key))
        if len(matches) != 1:
            raise ValueError('expected one local Cargo source for ' + key)
        directory = matches[0]
        archive = home / 'registry/cache' / directory.parent.name / (key + '.crate')
        if not archive.is_file() or hashes.get((name, version)) != digest(archive.read_bytes()):
            raise ValueError('unverified Cargo cache entry ' + key)
        text = (directory / 'Cargo.toml').read_text()
        license_id = re.search(r'^license\s*=\s*"([^"]+)"', text, re.M)
        filename = re.search(r'^license-file\s*=\s*"([^"]+)"', text, re.M)
        yield ('cargo/' + key, directory, license_id[1] if license_id else 'SEE LICENSE FILE',
               filename[1] if filename else None, f'https://crates.io/api/v1/crates/{name}/{version}/download')


def npm_packages(lock):
    root = lock.resolve().parent
    records = json.loads(lock.read_text())['packages']
    for path, spec in sorted(records.items()):
        if not path or spec.get('dev'):
            continue
        directory = (root / path).resolve()
        if not directory.is_relative_to(root / 'node_modules'):
            raise ValueError('outside npm installation')
        manifest = directory / 'package.json'
        if not manifest.exists() and spec.get('optional'):
            continue
        pkg = json.loads(manifest.read_text())
        name = path.split('node_modules/')[-1]
        if pkg['version'] != spec['version'] or pkg['name'] != name or not spec.get('integrity'):
            raise ValueError('unexpected npm package ' + name)
        license_id = pkg.get('license') or pkg.get('licenses') or 'UNKNOWN'
        if isinstance(license_id, dict):
            license_id = license_id.get('type', 'UNKNOWN')
        if isinstance(license_id, list):
            license_id = ' OR '.join(x['type'] if isinstance(x, dict) else x for x in license_id)
        yield ('npm/' + name + '@' + spec['version'], directory, license_id, None,
               f'https://www.npmjs.com/package/{name}/v/{spec["version"]}')


# Exact npm artifacts with verified license notices outside the npm tarball.
# Match both the lock integrity and the reviewed notice text before use.
SUPPLEMENTS = {
    1: ("301f4050590824408587f8ab34a498ac5da37809afd2eb54cfe32074e007206d", {
        "npm/babel-helper-vue-jsx-merge-props@2.0.3": "sha512-gsLiKK7Qrb7zYJNgiXKpXblxbV5ffSwR0f5whkPAaBAR4fhi6bwRZxX9wBlIc5M/v8CCkXUbXZL4N/nSE97cqg==",
        "npm/delegate@3.2.0": "sha512-IofjkYBZaZivn0V8nnsMJGBr4jVLxHDheKSW88PyxS5QC4Vo9ZbZVvhzlSxY87fVq3STR6r+4cGepyHkcWOQSw==",
        "npm/encode-utf8@1.0.3": "sha512-ucAnuBEhUK4boH2HjVYG5Q2mQyPorvv0u/ocS+zhdw0S8AlHYY+GOFhP1Gio5z4icpP2ivFSvhtFjQi8+T9ppw==",
        "npm/good-listener@1.2.2": "sha512-goW1b+d9q/HIwbVYZzZ6SsTr4IgE+WA44A0GmPIQstuOrgsFcT7VEJ48nmr9GaRtNu0XTKacFLGnBPAM6Afouw==",
        "npm/select@1.1.2": "sha512-OwpTSOfy6xSs1+pwcNrv0RBMOzI39Lp3qQKUTPVVPRjCdNa5JH/oPRiqsesIskK8TVgmRiHwO4KXlV2Li9dANA==",
        "npm/vue-count-to@1.0.13": "sha512-6R4OVBVNtQTlcbXu6SJ8ENR35M2/CdWt3Jmv57jOUM+1ojiFmjVGvZPH8DfHpMDSA+ITs+EW5V6qthADxeyYOQ==",
    }),
    2: ("61604d1a14ffc225b92fdf6b9975890043421773296cc063a7b6ac1af4da7239", {
        "npm/babel-runtime@6.26.0": "sha512-ITKNuq2wKlW1fJg9sSW52eepoYgZBggvOAHC0u/CYu/qxQ9EVzThCgR69BnSXLHjy2f7SY5zaQ4yt7H9ZVxY2g==",
    }),
    3: ("d6945b2d7ed29cb458a30dff52cc71d03ffbb2d7bec573a665c3f26c75605368", {
        "npm/regenerator-runtime@0.11.1": "sha512-MguG95oij0fC3QV3URf4V2SDYGJhJnJGqvIIgdECeODCT98wSWDAJ94SSuVpYQUoTcGUIL6L4yNB7j1DFFHSBg==",
    }),
}


def supplemental_notices(records):
    notices = Path("packaging/THIRD_PARTY_NOTICES.md").read_text()
    sections = notices.split("### Supplemental MIT ")
    matched = {}
    for number, (expected, packages) in SUPPLEMENTS.items():
        section = ("### Supplemental MIT " + sections[number]).strip()
        if digest(section.encode()) != expected:
            raise ValueError(f"review supplemental notice {number}")
        for key, integrity in packages.items():
            name = key[4:].rsplit("@", 1)[0]
            if records.get("node_modules/" + name, {}).get("integrity") == integrity:
                matched[key] = (number, expected)
    return matched


def collect(packages, report, out, supplements=None):
    groups = collections.defaultdict(list)
    for key, directory, expression, extra, source in packages:
        if key in report['packages']:
            continue
        files = [p for p in directory.iterdir() if LEGAL.match(p.name) and p.is_file()]
        for sub in ('LICENSES', 'licenses', 'LICENSE'):
            if (directory / sub).is_dir():
                files.extend(p for p in (directory / sub).rglob('*') if p.is_file())
        if extra:
            files.append(directory / extra)
        texts = {}
        for file in sorted(set(files)):
            if not file.resolve().is_relative_to(directory.resolve()) or file.is_symlink():
                raise ValueError('unsafe notice in ' + key)
            text = file.read_text(encoding='utf-8-sig', errors='strict').strip()
            if text:
                texts[file.relative_to(directory).as_posix()] = text
        # This version declares MIT OR Apache-2.0 but omits both texts from
        # the crate. Pin the MIT notice from the crate's exact VCS revision.
        if key == 'cargo/atoi_simd-0.16.1' and not texts:
            notice = Path('packaging/THIRD_PARTY_NOTICES.md').read_text().split('<!-- atoi_simd MIT -->')
            if len(notice) != 3 or digest(notice[1].lstrip('\n').encode()) != 'f155f18a8148391a82157dae8f5a300bb32fec6a338ae19dcb52de6f2f3dbe21':
                raise ValueError('review atoi_simd MIT notice')
            texts['LICENSE-MIT (upstream)'] = notice[1].strip()
        if not texts:
            for file in sorted(directory.iterdir()):
                if file.name.lower() not in ('readme', 'readme.md', 'readme.markdown') or file.is_symlink():
                    continue
                section = re.search(r'(?ims)^(?:#+\s*)?(?:licen[cs]e|copyright)\s*\n(.*?)(?:^#{1,2} |\Z)',
                                    file.read_text(errors='replace'))
                if section and 'permission is hereby granted' in section[1].lower() and 'the software is provided' in section[1].lower():
                    texts[file.name + ' (license)'] = section[1].strip()
                    break
        if not texts and expression == "MIT" and supplements and key in supplements:
            number, checksum = supplements[key]
            report["packages"][key] = {
                "license": expression, "source": source, "texts": {f"Supplemental MIT {number}": checksum}}
            out.write(f"- [{key}]({source}) (MIT, supplemental notice {number})\n")
            continue
        if not any(not f.lower().startswith(('authors', 'notice', 'patents')) for f in texts):
            report['missing'].append(key)
        if re.search(r'(?i)AGPL|GPL|BUSL|SSPL|UNKNOWN|UNLICENSED|PROPRIETARY|SEE LICENSE', expression):
            report['review'].append(key)
        report['packages'][key] = {'license': expression, 'source': source, 'texts': {f: digest(t.encode()) for f, t in texts.items()}}
        for filename, text in texts.items():
            groups[text].append((key, filename))
        out.write(f'- [{key}]({source}) ({expression})\n')
    for text, owners in groups.items():
        out.write('\n### ' + ', '.join(k + ' / ' + f for k, f in owners) + '\n\n')
        out.write(''.join('    ' + line + '\n' for line in text.splitlines()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--report', required=True, type=Path)
    parser.add_argument('--source-only', action='store_true', help='Read NUL-separated paths from stdin')
    parser.add_argument('--npm-lock', type=Path)
    parser.add_argument('--public-dir', type=Path)
    parser.add_argument('--notices', type=Path)
    args = parser.parse_args()
    report = dict(source={}, assets={}, packages={}, errors=[], missing=[], review=[])
    if args.source_only:
        names = sys.stdin.buffer.read().decode().strip('\0').split('\0')
        if not names or 'Cargo.lock' not in names:
            parser.error('expected git ls-files -z input')
        scan(((name, Path(name)) for name in names), report)
    else:
        if not (args.public_dir and args.npm_lock and args.notices):
            parser.error('supply --public-dir, --npm-lock and --notices')
        sources = (p for p in sorted(Path('.').rglob('*')) if p.is_symlink() or not p.is_dir())
        scan(((p.as_posix(), p) for p in sources), report)
        from package_zip import assets
        scan(assets(args.public_dir), report, True)
        if 'public/seo-themes/three-169.js' in report['assets'] and 'public/seo-themes/three-LICENSE.txt' not in report['assets']:
            report['errors'].append('missing three.js license')
        report['npm_lock_sha256'] = digest(args.npm_lock.read_bytes())
        with args.notices.open('w', encoding='utf8') as out:
            out.write(Path('packaging/THIRD_PARTY_NOTICES.md').read_text())
            out.write('\n## Adapted DNS, certificate and deployment plugins\nhttps://github.com/netcccyun/dnsmgr (21135012a59c8ec0209c5c61c8d4372836745c55) and https://github.com/skoerfgen/ACMECert\n')
            for license_file in ['LICENSE', 'ACME_LICENSE']:
                out.write('\n' + (Path('crates/rustdns-adapters/plugins') / license_file).read_text())
            out.write('\n\n## Resolved Rust packages\n\n')
            collect(cargo_packages(), report, out)
            out.write('\n\n## Frontend runtime packages\n\n')
            supplements = supplemental_notices(json.loads(args.npm_lock.read_text())['packages'])
            collect(npm_packages(args.npm_lock), report, out, supplements)
        report['notice_sha256'] = digest(args.notices.read_bytes())
    args.report.write_text(json.dumps(report, indent=2, sort_keys=True) + '\n')
    for key in ('source', 'assets', 'packages', 'errors', 'missing', 'review'):
        print(key, len(report[key]))
    for key in ('errors', 'missing', 'review'):
        for item in report[key]:
            print(key, item)
    return int(bool(report['errors'] or report['missing'] or report['review']))


if __name__ == '__main__':
    sys.dont_write_bytecode = True
    sys.exit(main())
