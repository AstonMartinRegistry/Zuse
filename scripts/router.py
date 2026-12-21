"""Find relevant comparisons without executing code from the target."""
import argparse
import html
import json
from pathlib import Path
import re
import tomllib
from urllib.parse import urljoin

if __package__:
    from .recipes import RECIPES
    from .project_hints import project_hints
else:
    from recipes import RECIPES
    from project_hints import project_hints

BUNDLES = {
    "zstats": {"zuse": "zuse::zstats::{nth_many_u32, percentiles, percentiles_with_top}"},
    "zglob": {"zuse": "zuse::zglob::Pattern"},
    "zglob-set": {"globset": "zuse::zglob::{Glob, GlobSet, GlobSetBuilder}"},
    "zimage": {"zuse": "zuse::zimage::{jpeg_rgba, jpeg_rgba_with, DecoderOptions}"},
    "zmap": {"str-aggregate": "zuse::zmap::{aggregate, aggregate_borrowed}", "zuse": "zuse::zmap::sum_by_key"},
    "zjson": {"zuse": "zuse::zjson::{resolve, resolve_mut}"},
    "zjson-parse": {"zuse-json-parser": "zuse::zjson_parse::from_slice"},
    "zbase64": {"base64-simd": "zuse::zcompress::base64"},
    "zlz4": {"lz4_flex": "zuse::zcompress::lz4"},
    "zutf8": {"smoothutf8": "zuse::zutf8::verify", "simdutf8": "zuse::zutf8::from_utf8"},
    "zsystem": {"zuse": "zuse::zsystem::ResponseBuffer"},
    "ztext": {"memchr": "zuse::ztext::memchr", "aho-corasick": "zuse::ztext::aho_corasick",
              "itoa": "zuse::ztext::itoa"},
    "zio": {"bstr": "zuse::zio::bstr", "bytes": "zuse::zio::bytes",
            "zuse-byte-lines": "zuse::zio::{ByteLines, VisitError}"},
    "zsort": {"itertools": "zuse::zsort::itertools", "zuse": "zuse::zsort::{by_u64, copy_by_u64, page_by}"},
}


def bundle_for(recipe):
    op = recipe["operation"]
    if op == "glob":
        return {"std": "zglob", "dependency": "zglob-set"}.get(recipe["method"])
    if op == "jpeg":
        return "zimage"
    if op in ("literal-search", "multi-search", "integer-format"):
        return "ztext"
    if op in ("line-reading", "fragmented-reads"):
        return "zio"
    if op == "pagination" and recipe["area"] == "algorithms":
        return "zsort"
    if recipe["method"] == "zuse-feature":
        return {"typed-json": "zjson-parse", "json-paths": "zjson"}.get(op)
    if op == "key-counts" and recipe["method"] == "std":
        return "zmap"
    if op == "utf8" and recipe["method"] == "dependency":
        return "zutf8"
    return {"base64-encode": "zbase64", "base64-decode": "zbase64", "lz4": "zlz4",
            "percentiles": "zstats", "buffer-reuse": "zsystem"}.get(op)


BASE = "https://github.com/dkkgto/Zuse/blob/main/docs/"
MAP = Path(__file__).resolve().parents[1] / "docs/ROUTER.md"


def routes():
    for line in MAP.read_text(encoding="utf8").splitlines():
        if not line.startswith("| ["):
            continue
        link, crates, first, result, caveat = (s.strip() for s in line.strip("|").split("|"))
        name, path = re.fullmatch(r"\[(.+?)\]\((.+?)\)", link).groups()
        page, sep, anchor = path.partition("#")
        if page.endswith("/"):
            page += "README.md"
        source = urljoin(BASE, page) + sep + anchor
        yield dict(workload=name, crates=[] if crates == "—" else crates.split(", "), try_first=first,
                   evidence=result, check=caveat, source=source, bundle=bundle_for(RECIPES[name]), **RECIPES[name])


def catalog():
    rows = list(routes())
    if len(rows) != len(RECIPES) or {r["workload"] for r in rows} != RECIPES.keys():
        raise ValueError("Each measured workload needs exactly one matching recipe")
    return dict(schema_version=1, instructions="https://github.com/dkkgto/Zuse/blob/main/OPTIMIZE.md",
                policy=dict(status="research", auto_apply=False,
                            baseline="Measure the current implementation on the target project.",
                            validation="Preserve behavior. Test each change alone and in combination.",
                            default_min_pairs_per_input=6, default_min_throughput_gain_percent=3,
                            default_min_win_fraction=0.75, independent_confirmation=True,
                            fallback="Keep the original on mismatch, insufficient evidence or material regression."),
                bundles=BUNDLES, optimizations=rows)


def render(rows):
    print("""<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Zuse · Crate Map</title>
<style>
body{margin:5% auto;padding:0 5%;max-width:1150px;background:#101112;color:#eee;font:16px/1.5 system-ui}
header,small{font:14px monospace;letter-spacing:.12em;color:#bbb}
header{padding:12px 0;border-bottom:1px solid #555}
main{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,310px),1fr));gap:16px}
article{background:#1c1d1f;padding:20px;border-top:2px solid #aaa}
h1{font-size:clamp(36px,6vw,74px);letter-spacing:-.05em;margin:.35em 0}
h2{font-size:19px;margin:10px 0} p{color:#ccc} a{color:white}
input{font:inherit;padding:12px;width:100%;box-sizing:border-box}
output{display:block;margin:16px 0;color:#ccc} [hidden]{display:none}
</style><header>█▓▒░ ZUSE / RUST PERFORMANCE TOOLKIT</header>
<h1>Crate Map</h1><p>Find a workload, then test the suggested option against your own code.
Results apply to the linked comparisons only.</p>
<input type="search" aria-label="Search comparisons" placeholder="Search workloads or crates">
<output aria-live="polite"></output><main>""")
    for row in rows:
        category, name = row["workload"].split(" · ", 1)
        esc = html.escape
        print(f"""<article><small>{esc(category.upper())}</small>
<h2>{esc(name)}</h2>Try <strong>{esc(row['try_first'])}</strong>
<p>{esc(row['evidence'])}</p><p>{esc(row['check'])}</p>
<p>{esc(', '.join(row['crates']))}</p><a href="{esc(row['source'])}">View evidence ↗</a></article>""")
    print("""</main><script>
const input=document.querySelector('input');
function filter(){
 let count=0;
 for(const card of document.querySelectorAll('article')){
  card.hidden=!card.textContent.toLowerCase().includes(input.value.trim().toLowerCase());
  if(!card.hidden)count++;
 }
 document.querySelector('output').textContent=count+' comparisons';
}
input.oninput=filter;filter();
</script></html>""")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    inputs = parser.add_mutually_exclusive_group()
    inputs.add_argument("--lock", type=Path)
    inputs.add_argument("--project", type=Path, help="Read Cargo.lock and Rust source for clues only")
    parser.add_argument("--bundle", choices=sorted(BUNDLES))
    parser.add_argument("--area", choices=sorted({r["area"] for r in RECIPES.values()}))
    parser.add_argument("--catalog", action="store_true", help="Export the complete GitHub JSON catalog")
    parser.add_argument("--query", default="")
    fmt = parser.add_mutually_exclusive_group()
    fmt.add_argument("--html", action="store_true")
    fmt.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if args.catalog:
        if args.project or args.lock or args.bundle or args.area or args.query or args.json or args.html:
            parser.error("--catalog exports the full catalog and cannot take filters or another format")
        print(json.dumps(catalog(), ensure_ascii=False, indent=2))
        return
    pool = list(routes())
    if args.project:
        try:
            pool = project_hints(args.project, pool)
        except (OSError, ValueError) as error:
            parser.error(str(error))
    names = None
    if args.lock:
        with args.lock.open("rb") as stream:
            names = {pkg["name"] for pkg in tomllib.load(stream).get("package", [])}
    rows = [r for r in pool
            if (args.area is None or args.area == r["area"])
            and (args.bundle is None or args.bundle == r["bundle"])
            and (names is None or names.intersection(r["crates"]))
            and args.query.casefold() in " ".join(str(v) for k, v in r.items() if k != "source").casefold()]
    if args.html:
        render(rows)
    elif args.json:
        print(json.dumps(rows, ensure_ascii=False, indent=2))
    elif not rows:
        print("No comparisons matched. Try a workload search without --lock.")
    else:
        for r in rows:
            if r.get("locations"):
                hit = r["locations"][0]
                print(f"{hit['file']}:{hit['line']} ({hit['signal']})")
            print(f"{r['workload']} → test {r['try_first']}\n  {r['evidence']}\n  {r['change']}\n  {r['check']}\n  {r['verify']}\n  {r['source']}")


if __name__ == "__main__":
    main()
