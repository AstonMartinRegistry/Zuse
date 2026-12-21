"""Check relative documentation links, component index and source artifact list."""
import json
import sys
import re
import subprocess
from pathlib import Path
from urllib.parse import unquote
from functools import lru_cache
from xml.etree import ElementTree
root=Path(__file__).resolve().parents[1]
tracked=set(subprocess.check_output(['git','ls-files','-z'],cwd=root).decode().split('\0'))-{''}
@lru_cache(maxsize=None)
def headings(path):
    # The project uses ATX headings. GitHub removes punctuation from their IDs.
    anchors = set()
    for title in re.findall(r"^#+ (.*)", path.read_text(), re.M):
        title = re.sub(r"\[([^]]+)\]\([^)]+\)", r"\1", title.lower())
        base = re.sub(r"[^\w -]", "", title).replace(" ", "-")
        anchor = base
        n = 0
        while anchor in anchors:
            n += 1
            anchor = f"{base}-{n}"
        anchors.add(anchor)
    return anchors


for filename in sorted(tracked):
    f=root/filename
    assert not f.is_symlink()
    assert not set(f.parts).intersection({'.env','target','.aws','.ssh','node_modules'})
    if f.suffix=='.svg': ElementTree.parse(f)
    if f.suffix=='.md':
        for rel in re.findall(r'\]\(([^)]+)\)', f.read_text()):
            if rel.startswith(('https://','http://')): continue
            path, _, anchor = rel.partition('#')
            p = (f.parent / unquote(path)).resolve() if path else f
            if anchor:
                document = p / 'README.md' if p.is_dir() else p
                if document.suffix == '.md':
                    assert unquote(anchor) in headings(document), (filename, rel)
            target = p.relative_to(root).as_posix()
            if p.is_dir():
                # GitHub links to raw sample directories need tracked contents.
                assert any(name.startswith(target + '/') for name in tracked), (filename, rel)
            else:
                assert target in tracked, (filename, rel)
for row in (root / "README.md").read_text().splitlines():
    if row.startswith("| ["):
        module, origin, result, baseline, use = (v.strip() for v in row.strip("|").split("|"))
        assert all((module, origin, result, baseline, use)), row
subprocess.run([sys.executable, "-B", root / "scripts/public_baselines.py"], check=True)
modules=json.loads((root/'scripts/modules.json').read_text())
assert (root/'README.md').read_text().count('| Module | Origin | Measured result | Baseline | When to use it |') == len({m[0] for m in modules})
for _,name,*_ in modules:
    assert name+'/README.md' in tracked
    assert f']({name}/)' in (root/'README.md').read_text()
    rows=[line for line in (root/'README.md').read_text().splitlines() if line.startswith(f'| [{name}]')]
    assert rows, name
    for row in rows:
        guidance=row.strip('|').split('|')[-1].strip()
        assert guidance and f'**When to use it**\n\n{guidance}' in (root/name/'README.md').read_text(),name
subprocess.run([sys.executable, '-B', root / 'scripts/bert_languages.py', '--check'], check=True)
subprocess.run([sys.executable, '-B', root / 'scripts/bert_ids.py'], check=True)
preview = subprocess.check_output([sys.executable, '-B', 'scripts/preview.py'], cwd=root)
assert preview.count(b'<details>') == len(modules)
export = subprocess.check_output([sys.executable, '-B', 'scripts/router.py', '--catalog'], cwd=root)
assert export == (root/'optimizations.json').read_bytes(), 'Regenerate optimizations.json with scripts/router.py --catalog'
assert f"Browse all {len(json.loads(export)['optimizations'])} workload comparisons" in (root/'docs/ROUTER.md').read_text()
for sample in ("routed-six-b511b27", "selected-six-b41b11c", "selected-six-2715a6f", "selected-six-7229113"):
    folder = root / "docs/samples" / sample
    actual = subprocess.check_output([sys.executable, "-B", folder / "report.py"], cwd=root)
    assert actual == (folder / "results.txt").read_bytes(), sample
subprocess.run([sys.executable, "-B", root / "docs/samples/record-reuse/alloc/report.py"], check=True)
subprocess.run([sys.executable, "-B", root / "docs/samples/selected-six-7229113/systems.py"], check=True)
print(len(tracked),'tracked files,',len(modules),'components, local links and SVG markup OK')
