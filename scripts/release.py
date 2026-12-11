"""Prepare a local, self-contained release. Never commit/tag/push/deploy."""
import argparse, hashlib, json, platform, subprocess, tarfile, tomllib
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent

def metadata(root):
    version = tomllib.loads((root / 'Cargo.toml').read_text())['package']['version']
    lock = tomllib.loads((root / 'Cargo.lock').read_text())
    assert any(p['name'] == 'isitrustyet' and p['version'] == version for p in lock['package']), 'Manifest/lock version mismatch'
    assert version in (root / 'CHANGELOG.md').read_text(), 'Release notes missing'
    for name in ('observatory', 'maintain'):
        assert (root / 'target/release' / name).is_file(), f'Build missing: {name}'
    return version

def main():
    parser = argparse.ArgumentParser(); parser.add_argument('--check', action='store_true'); args = parser.parse_args()
    version = metadata(ROOT)
    if args.check:
        print(f'Release prerequisites valid: {version}'); return
    out = ROOT / 'artifacts'; out.mkdir(exist_ok=True)
    if out.is_symlink(): raise SystemExit('Refusing symlink artifacts directory')
    archive = out / f'isitrustyet-{version}-{platform.machine()}-{platform.system().lower()}.tar.gz'
    if archive.exists(): raise SystemExit(f'Refusing to overwrite {archive}')
    with tarfile.open(archive, 'x:gz') as tar:
        for name in ('observatory', 'maintain'): tar.add(ROOT / 'target/release' / name, arcname=f'bin/{name}')
        for name in ('config.toml','data/migrations','static','README.md','LICENSE','docs'): tar.add(ROOT/name,arcname=name)
    with tarfile.open(archive) as tar:
        assert 'bin/observatory' in tar.getnames() and 'config.toml' in tar.getnames()
    (out / f'{archive.name}.sha256').write_text(hashlib.sha256(archive.read_bytes()).hexdigest()+'  '+archive.name+'\n')
    rev = subprocess.run(['git','rev-parse','HEAD'],cwd=ROOT,text=True,capture_output=True)
    dirty = subprocess.check_output(['git','status','--porcelain'],cwd=ROOT,text=True)
    (out / f'{archive.name}.json').write_text(json.dumps({'version':version,'revision':rev.stdout.strip() or 'uncommitted','dirty':bool(dirty),'archive':archive.name},indent=2)+'\n')
    print(archive)
if __name__ == '__main__': main()
