"""Find relevant comparisons without executing code from the target."""
import argparse
import hashlib
import html
import json
from pathlib import Path
import re
import tomllib
from urllib.parse import urljoin

if __package__:
    from . import checklist
    from .evidence import TOPICS, profiles
    from .recipes import RECIPES
    from .project_hints import project_hints
else:
    import checklist
    from evidence import TOPICS, profiles
    from recipes import RECIPES
    from project_hints import project_hints

BUNDLES = {
    "phase3": {"zuse": "zuse::routing::{sort, utf8, decimal, search}"},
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
    "zsystem": {"zuse": "zuse::zsystem::{ResponseBuffer, RecordBuffers, increment}"},
    "ztext": {"memchr": "zuse::ztext::memchr", "aho-corasick": "zuse::ztext::aho_corasick",
              "itoa": "zuse::ztext::itoa"},
    "zio": {"bstr": "zuse::zio::bstr", "bytes": "zuse::zio::bytes",
            "zuse-byte-lines": "zuse::zio::{ByteLines, VisitError}"},
    "zsort": {"itertools": "zuse::zsort::itertools", "zuse": "zuse::zsort::{by_u64, copy_by_u64, page_by}"},
}


def bundle_for(recipe):
    op = recipe["operation"]
    if recipe["method"] == "zuse-feature" and op in ("byte-sort", "utf8", "integer-format", "multi-search"):
        return "phase3"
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
        return {"record-reuse": "zsystem", "percentiles": "zstats", "typed-json": "zjson-parse", "json-paths": "zjson"}.get(op)
    if op == "key-counts" and recipe["method"] == "std":
        return "zmap"
    if op == "utf8" and recipe["method"] == "dependency":
        return "zutf8"
    return {"base64-encode": "zbase64", "base64-decode": "zbase64", "lz4": "zlz4",
            "percentiles": "zstats", "buffer-reuse": "zsystem"}.get(op)


BASE = "https://github.com/bleuclid/zuse/blob/main/docs/"
MAP = Path(__file__).resolve().parents[1] / "docs/ROUTER.md"


# Refresh only after repeating the checks in docs/TYPED-JSON.md.
PARSER_SHA256 = "68dc6ac3d986d7afc396fc482184d2e7f188f8d4ff4bb001547ffcf3500de46d"


def parser_digest(root):
    """Bind previous test evidence to the backend sources and Cargo wiring."""
    backend = root / "zjson/parser"
    files = [backend / "Cargo.toml", backend / "build.rs", *sorted((backend / "src").rglob("*"))]
    digest = hashlib.sha256()
    for path in files:
        if path.is_dir():
            continue
        data = path.read_bytes()
        if path.name == "Cargo.toml":
            data = data.replace(b"\r\n", b"\n")
        digest.update(path.relative_to(root).as_posix().encode() + b"\0")
        digest.update(hashlib.sha256(data).digest())
    cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf8"))
    wiring = [cargo["features"]["zjson-parse"], cargo["dependencies"]["zuse-json-parser"]]
    digest.update(json.dumps(wiring, sort_keys=True).encode())
    return digest.hexdigest()


def parser_action(root):
    try:
        if parser_digest(root) == PARSER_SHA256:
            return "benchmark_if_compatible"
    except (OSError, ValueError, KeyError, TypeError):
        pass
    return "reverify_backend"


def routes():
    for line in MAP.read_text(encoding="utf8").splitlines():
        if not line.startswith("| ["):
            continue
        link, crates, first, origin, baseline, result, caveat = (s.strip() for s in line.strip("|").split("|"))
        name, path = re.fullmatch(r"\[(.+?)\]\((.+?)\)", link).groups()
        page, sep, anchor = path.partition("#")
        if page.endswith("/"):
            page += "README.md"
        source = urljoin(BASE, page) + sep + anchor
        routing = {}
        if bundle_for(RECIPES[name]) == "zjson-parse":
            routing["parser_action"] = parser_action(MAP.parents[1])
        if name in {v[0] for v in TOPICS.values()}:
            routing["profiles"] = {k: v for k, v in profiles().items() if v["workload"] == name}
        yield dict(**routing, workload=name, crates=[] if crates == "—" else crates.split(", "), try_first=first,
                   origin=origin, baseline=baseline,
                   evidence=result, check=caveat, source=source, bundle=bundle_for(RECIPES[name]), **RECIPES[name])


def catalog():
    rows = list(routes())
    if len(rows) != len(RECIPES) or {r["workload"] for r in rows} != RECIPES.keys():
        raise ValueError("Each measured workload needs exactly one matching recipe")
    return dict(schema_version=1, instructions="https://github.com/bleuclid/zuse/blob/main/OPTIMIZE.md",
                policy=dict(routing="enabled",
                            build_selection=dict(command="cargo zuse select", default_pairs=10,
                                small_gain_percent=0.5, min_pairs_for_small_gain=10, small_gain_win_fraction=0.90,
                                small_gain_order_check="At least 0.25% gain in a strict majority of each order.",
                                confirmation="Qualify again on a distinct input."), runtime="zuse::route::Route::calibrate", status="research", auto_apply=False,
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
        detail = ""
        if row.get("profiles"):
            choices = []
            for key, plan in row["profiles"].items():
                target = plan["runtime"] if plan["action"] == "benchmark_candidate" else ", ".join(plan["controls"])
                choices.append(f"<li>{esc(key)} → {esc(target)} ({plan['passed']}/6 candidate passes)</li>")
            detail = "<details><summary>Compare input profiles</summary><ul>" + "".join(choices) + "</ul></details>"
        print(f"""<article><small>{esc(category.upper())}</small>
<h2>{esc(name)}</h2>Try <strong>{esc(row['try_first'])}</strong>
<p>{esc(row['origin'])} · Baseline — {esc(row['baseline'])}</p><p>{esc(row['evidence'])}</p><p>{esc(row['check'])}</p>
<p>{esc(', '.join(row['crates']))}</p>{detail}<a href="{esc(row['source'])}">View evidence ↗</a></article>""")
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


def summarize(rows):
    """Group alternative implementations without treating a source match as a win."""
    groups = {}
    for row in rows:
        op = row["operation"]
        group = groups.setdefault(op, dict(operation=op, comparisons=0, locations=[],
                                           locked_versions={}, bundles=[], origins=[], baselines=[]))
        group["comparisons"] += 1
        if "parser_action" in row:
            group["parser_action"] = row["parser_action"]
        for field in ("origin", "baseline"):
            if row[field] not in group[field + "s"]:
                group[field + "s"].append(row[field])
        for loc in row.get("locations", []):
            if loc not in group["locations"] and len(group["locations"]) < 3:
                group["locations"].append(loc)
        group["locked_versions"].update(row.get("locked_versions", {}))
        if row["bundle"] and row["bundle"] not in group["bundles"]:
            group["bundles"].append(row["bundle"])
    return list(groups.values())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--route", metavar="PROFILE", help="Choose a benchmark priority, e.g. utf8/variable_ascii")
    parser.add_argument("--profiles", action="store_true", help="List every measured workload profile")
    inputs = parser.add_mutually_exclusive_group()
    inputs.add_argument("--lock", type=Path)
    inputs.add_argument("--project", type=Path, help="Read Cargo.lock and Rust source for clues only")
    parser.add_argument("--bundle", choices=sorted(BUNDLES))
    parser.add_argument("--area", choices=sorted({r["area"] for r in RECIPES.values()}))
    parser.add_argument("--operation", help="Exact operation ID from the summary")
    parser.add_argument("--summary", action="store_true",
                        help="Group matching comparisons by operation. Use --json for agents.")
    parser.add_argument("--catalog", action="store_true", help="Export the complete GitHub JSON catalog")
    parser.add_argument("--query", default="")
    fmt = parser.add_mutually_exclusive_group()
    fmt.add_argument("--html", action="store_true")
    fmt.add_argument("--json", action="store_true")
    reports = parser.add_mutually_exclusive_group()
    reports.add_argument("--checklist", action="store_true",
                         help="Emit a mandatory JSON checklist for the whole --project scan")
    reports.add_argument("--validate-checklist", metavar="FILE", type=Path,
                         help="Check a completed JSON report. Optionally rescan the original --project.")
    args = parser.parse_args()
    if args.checklist or args.validate_checklist:
        if (args.lock or args.query or args.operation or args.area or args.bundle or args.html
                or args.summary or args.profiles or args.route is not None or args.catalog):
            parser.error("Checklists require an unfiltered scan")
        if args.checklist and not args.project:
            parser.error("--checklist requires --project")
        try:
            template = (checklist.generate(project_hints(args.project, list(routes())))
                        if args.project else None)
            if args.checklist:
                print(json.dumps(template, ensure_ascii=False, indent=2))
                return
            result = checklist.validate(checklist.load(args.validate_checklist), template)
        except (OSError, ValueError) as error:
            parser.error(str(error))
        print(json.dumps(result, ensure_ascii=False, indent=2))
        if not result["complete"]:
            raise SystemExit(1)
        return
    if (args.summary or args.operation) and (args.route is not None or args.profiles or args.catalog):
        parser.error("--summary and --operation filter comparisons only")
    if args.summary and args.html:
        parser.error("Use --summary with text or --json")
    if args.route is not None or args.profiles:
        if (args.project or args.lock or args.bundle or args.area or args.query or args.catalog
                or args.html or (args.route is not None and args.profiles)):
            parser.error("Use --route or --profiles alone, optionally with --json")
        selected = profiles() if args.profiles else {
            args.route: profiles().get(args.route, dict(action="keep_original", reason="Unknown profile"))}
        if args.json:
            print(json.dumps(selected, ensure_ascii=False, indent=2))
        else:
            for key, plan in selected.items():
                if plan["action"] == "keep_original":
                    print(f"{key} → keep original (unknown profile)")
                    continue
                choice = plan["runtime"] if plan["action"] == "benchmark_candidate" else ", ".join(plan["controls"])
                print(f"{key} → test {choice} first ({plan['passed']}/{plan['runs']} candidate passes)")
                if not args.profiles:
                    print("Controls:", ", ".join(plan["controls"]))
                    print("Confirm equivalent output and local performance on independent batches before switching.")
        return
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
            and (args.operation is None or args.operation == r["operation"])
            and (args.bundle is None or args.bundle == r["bundle"])
            and (names is None or names.intersection(r["crates"]))
            and args.query.casefold() in " ".join(str(v) for k, v in r.items() if k != "source").casefold()]
    if args.summary:
        groups = summarize(rows)
        if args.json:
            print(json.dumps(groups, ensure_ascii=False, indent=2))
        elif not groups:
            print("No matching operations. Try removing filters.")
        else:
            print(f"{len(groups)} operations · {len(rows)} comparisons · verify with a profiler")
            for group in groups:
                loc = next(iter(group["locations"]), None)
                hint = (f"{loc['file']}:{loc['line']}" if loc else
                        ", ".join(group["locked_versions"]) or "catalog")
                print(f"{group['operation']:<24} {group['comparisons']:>2}  {hint}")
            print("Replace --summary with --operation ID to see controls and checks.")
    elif args.html:
        render(rows)
    elif args.json:
        print(json.dumps(rows, ensure_ascii=False, indent=2))
    elif not rows:
        print("No comparisons matched. Try a workload search without --lock.")
    else:
        for r in rows:
            if "profiles" in r:
                print(next(iter(r["profiles"].values()))["runtime"], "→ benchmark for", ", ".join(
                    k for k, v in r["profiles"].items() if v["action"] == "benchmark_candidate"))
            if "parser_action" in r:
                print("zjson-parse", r["parser_action"])
            if r.get("locations"):
                hit = r["locations"][0]
                print(f"{hit['file']}:{hit['line']} ({hit['signal']})")
            print(f"{r['workload']} → test {r['try_first']} ({r['origin']})\n  Baseline — {r['baseline']}\n  {r['evidence']}\n  {r['change']}\n  {r['check']}\n  {r['verify']}\n  {r['source']}")


if __name__ == "__main__":
    main()
