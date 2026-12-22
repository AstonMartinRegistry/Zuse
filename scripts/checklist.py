"""Generate and validate a portable optimization handoff. No target execution."""
from collections import Counter
import hashlib
import json
import math
from pathlib import Path

AREAS = ("Work and algorithms", "Libraries", "Memory and I/O", "Hot loops",
         "Concurrency", "Build")
CONTEXT = ("zuse_revision", "baseline", "environment", "bottlenecks", "training_input", "holdout_input")
RESOURCES = ("peak_memory", "clean_build_time")
VERDICTS = ("keep", "conditional", "revert", "insufficient_evidence")
OUTCOMES = ("kept", "rejected", "control", "inapplicable", "blocked", "deferred")


def fingerprint():
    root = Path(__file__).resolve().parents[1]
    digest = hashlib.sha256()
    for file in ("OPTIMIZE.md", "optimizations.json", "scripts/router.py",
                 "scripts/checklist.py", "scripts/project_hints.py"):
        digest.update((root / file).read_text(encoding="utf8").encode())
    return digest.hexdigest()


def checksum(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()


def generate(matches):
    # Keep the original scan separate from editable results. A later source edit
    # can legitimately remove a match or add dependencies.
    scan = {}
    for row in matches:
        name = row["workload"]
        scan[name] = {k: row[k] for k in ("operation", "try_first", "method", "bundle",
                                          "parser_action", "locations", "locked_versions") if k in row}
        if "profiles" in row:
            scan[name]["profiles"] = list(row["profiles"])
    return {
        "schema": 1,
        "guide_sha256": fingerprint(),
        "scan_sha256": checksum(scan),
        "scan": scan,
        "context": dict.fromkeys(CONTEXT, ""),
        "areas": dict.fromkeys(AREAS, ""),
        "candidates": {name: entry() for name in scan},
        "additional": {},
        "resources": {key: {"trial": "", "measurements": ""} for key in RESOURCES},
        "fast_reference": "",
        "runtime_comparison": "",
        "runtime_ratios": {"training": {}, "confirmation": {}},
        "recommendation": {"verdict": "", "reason": ""},
        "final_checks": "",
        "tradeoffs": "",
    }


def entry():
    return dict(status="pending", reason="", tests="", training="", confirmation="")


def filled(value):
    return isinstance(value, str) and value.strip().lower() not in {
        "", "-", "?", "pending", "todo", "tbd", "n/a", "none", "unknown"}


def validate(report, expected=None):
    if not isinstance(report, dict) or report.get("schema") != 1:
        raise ValueError("Expected a Zuse checklist with schema 1")
    if report.get("guide_sha256") != fingerprint():
        raise ValueError("Guide or router differs. Use the checkout that generated this report.")
    scan = report.get("scan")
    if not isinstance(scan, dict) or not scan or report.get("scan_sha256") != checksum(scan):
        raise ValueError("Original scan missing or changed. Regenerate from the baseline.")
    if expected is not None and scan != expected["scan"]:
        raise ValueError("Project matches differ. Check against the original baseline.")
    issues = []
    for section, names in (("context", CONTEXT), ("areas", AREAS)):
        group = report.get(section)
        if not isinstance(group, dict):
            raise ValueError(f"Missing {section}")
        issues.extend(f"missing {section}.{k}" for k in names if not filled(group.get(k)))
    for key in ("final_checks", "tradeoffs", "fast_reference", "runtime_comparison"):
        if not filled(report.get(key)):
            issues.append(f"missing {key}")
    candidates, extra = report.get("candidates"), report.get("additional")
    if not isinstance(candidates, dict) or not isinstance(extra, dict):
        raise ValueError("Expected candidates and additional objects")
    if scan.keys() & extra.keys():
        raise ValueError("Duplicate candidate in additional")
    if candidates.keys() != scan.keys():
        issues.extend(f"missing candidate {k}" for k in sorted(scan.keys() - candidates.keys()))
        issues.extend(f"move new candidate to additional: {k}" for k in sorted(candidates.keys() - scan.keys()))
    rows = candidates | extra
    resources = report.get("resources")
    resource_kept = False
    for key in RESOURCES:
        trial = resources.get(key) if isinstance(resources, dict) else None
        if not isinstance(trial, dict):
            issues.append(f"missing resources.{key}")
            continue
        name = trial.get("trial")
        row = rows.get(name) if filled(name) else None
        if not isinstance(row, dict) or row.get("status") not in ("kept", "rejected", "blocked", "deferred"):
            issues.append(f"resources.{key}.trial must name a concrete candidate")
        elif row["status"] == "kept":
            resource_kept = True
        if not filled(trial.get("measurements")):
            issues.append(f"missing resources.{key}.measurements")
    ratios = report.get("runtime_ratios")
    for phase in ("training", "confirmation"):
        values = ratios.get(phase) if isinstance(ratios, dict) else None
        if not isinstance(values, dict) or (resource_kept and not values):
            issues.append(f"missing runtime_ratios.{phase}")
            continue
        for workload, ratio in values.items():
            if (not filled(workload) or type(ratio) not in (int, float)
                    or (isinstance(ratio, float) and not math.isfinite(ratio)) or ratio < 1):
                issues.append(f"runtime_ratios.{phase}.{workload} must preserve the fast reference (>= 1)")
    decision = report.get("recommendation")
    if not isinstance(decision, dict) or decision.get("verdict") not in VERDICTS:
        issues.append("missing or invalid recommendation.verdict")
    if not isinstance(decision, dict) or not filled(decision.get("reason")):
        issues.append("missing recommendation.reason")
    counts = Counter()
    for name, row in rows.items():
        if not filled(name) or not isinstance(row, dict):
            raise ValueError("Expected a named result object for each candidate")
        status = row.get("status")
        if status not in OUTCOMES:
            issues.append(f"{name}: pending or invalid status")
            continue
        counts[status] += 1
        if status in ("blocked", "deferred"):
            issues.append(f"{name}: {status}")
        required = ["reason"]
        if status == "control":
            required.append("training")
        if status == "kept":
            required.extend(("tests", "training", "confirmation"))
        if status == "rejected" and not (filled(row.get("tests")) or filled(row.get("training"))):
            issues.append(f"{name}: provide a failed check or benchmark result")
        issues.extend(f"{name}: missing {k}" for k in required if not filled(row.get(k)))
    if counts["kept"]:
        ctx = report["context"]
        a, b = ctx.get("training_input"), ctx.get("holdout_input")
        if filled(a) and filled(b) and a.strip().casefold() == b.strip().casefold():
            issues.append("Kept changes require distinct inputs")
    return {"complete": not issues, "matched": len(scan), "additional": len(extra),
            "outcomes": dict(counts), "issues": issues}


def load(path):
    def unique(items):
        obj = {}
        for k, v in items:
            if k in obj:
                raise ValueError(f"Duplicate key {k}")
            obj[k] = v
        return obj
    return json.loads(path.read_text(encoding="utf8"), object_pairs_hook=unique)
