from pathlib import Path
import shutil
root = Path(__file__).resolve().parent.parent
for name in ('target', 'artifacts'):
    p = root / name
    if p.is_symlink():
        raise SystemExit(f'Refusing to remove symlink: {p}')
    if p.exists():
        shutil.rmtree(p)
