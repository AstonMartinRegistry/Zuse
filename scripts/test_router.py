"""Exercise the GitHub catalog and the local read-only matcher."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


def run(*args):
    return subprocess.check_output([sys.executable, "-B", ROOT / "scripts/router.py", *args])


class RouterTest(unittest.TestCase):
    def test_parser_verification(self):
        from router import parser_action
        route, = json.loads(run("--bundle", "zjson-parse", "--json"))
        self.assertEqual(route["parser_action"], "benchmark_if_compatible")
        self.assertEqual(route["signals"], ["serde_json::from_slice"])
        group, = json.loads(run("--operation", "typed-json", "--summary", "--json"))
        self.assertEqual(group["parser_action"], route["parser_action"])
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            self.assertEqual(parser_action(root), "reverify_backend")
            shutil.copyfile(ROOT / "Cargo.toml", root / "Cargo.toml")
            backend = root / "zjson/parser"
            shutil.copytree(ROOT / "zjson/parser", backend)
            self.assertEqual(parser_action(root), "benchmark_if_compatible")
            (backend / "build.rs").write_text("fn main() {}")
            self.assertEqual(parser_action(root), "reverify_backend")

    def test_checklist(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "Cargo.toml").write_text("[workspace]\n")
            source = root / "lib.rs"
            source.write_text("serde_json::from_slice(data); // PRIVATE_SENTINEL")
            args = ("--project", root)
            raw = run(*args, "--checklist")
            self.assertNotIn(b"PRIVATE_SENTINEL", raw)
            self.assertNotIn(str(root).encode(), raw)
            data = json.loads(raw)
            rows = json.loads(run(*args, "--json"))
            self.assertEqual(set(data["candidates"]), {r["workload"] for r in rows})
            self.assertEqual(sum(r["operation"] == "typed-json" for r in rows), 2)
            report = root / "report.json"

            def check(code, *flags):
                report.write_text(json.dumps(data))
                proc = subprocess.run([sys.executable, "-B", ROOT / "scripts/router.py",
                                       "--validate-checklist", report, *flags], capture_output=True)
                self.assertEqual(proc.returncode, code, (proc.stdout, proc.stderr))
                if code < 2:
                    self.assertEqual(json.loads(proc.stdout)["complete"], code == 0)

            check(1)
            for group in ("context", "areas"):
                for key in data[group]:
                    data[group][key] = "example " + key
            data.update(final_checks="Tests passed", tradeoffs="Measured RSS unchanged",
                        fast_reference="Custom build, 10 and 13 ms",
                        runtime_comparison="Retained identical fast build")
            data["recommendation"].update(verdict="keep", reason="Faster within the client's memory limit")
            for metric, name in (("peak_memory", "smaller cache"), ("clean_build_time", "more units")):
                data["additional"][name] = dict(status="rejected", reason="Slower",
                                                training="10 to 11 ms")
                data["resources"][metric].update(trial=name, measurements="No repeatable reduction")
            for row in data["candidates"].values():
                row.update(status="inapplicable", reason="Outside the profiled operation")
            extra = data["additional"]["custom"] = dict(status="kept", reason="Less work")
            check(1)
            extra.update(tests="Passed", training="12 to 10 ms", confirmation="15 to 13 ms")
            check(0, *args)
            for group, key in ((data["resources"]["peak_memory"], "measurements"),
                               (data["resources"]["clean_build_time"], "trial"),
                               (data["recommendation"], "reason"), (data, "runtime_comparison")):
                value = group.pop(key)
                check(1)
                group[key] = value
            trial = data["resources"]["peak_memory"]
            trial["trial"] = "missing"
            check(1)
            trial["trial"] = "custom"
            check(1)
            ratios = data["runtime_ratios"]
            ratios["training"]["batch"] = 1.01
            ratios["confirmation"]["batch"] = 0.99999
            check(1)
            ratios["confirmation"]["batch"] = True
            check(1)
            ratios["confirmation"]["batch"] = 1.0
            check(0)
            trial["trial"] = "smaller cache"
            for status in ("blocked", "deferred", "invalid"):
                extra["status"] = status
                check(1)
            extra["status"] = "kept"
            ctx = data["context"]
            saved = ctx["holdout_input"]
            ctx["holdout_input"] = ctx["training_input"]
            check(1)
            ctx["holdout_input"] = saved
            source.write_text("fn main() {}")
            check(0)
            check(2, *args)
            name, entry = data["candidates"].popitem()
            check(1)
            data["candidates"][name] = entry
            data["scan"].pop(name)
            check(2)
            data["scan"] = json.loads(raw)["scan"]
            data["guide_sha256"] = "stale"
            check(2)
            check(2, "--area", "build")

    def test_summary(self):
        rows = json.loads(run("--json"))
        groups = json.loads(run("--summary", "--json"))
        self.assertEqual(len(groups), len({r["operation"] for r in rows}))
        self.assertEqual(sum(g["comparisons"] for g in groups), len(rows))
        self.assertEqual(json.loads(run("--operation", "record-reuse", "--json")),
                         [r for r in rows if r["operation"] == "record-reuse"])
        self.assertIn(b"--operation", run("--summary"))
        self.assertEqual(json.loads(run("--operation", "absent", "--summary", "--json")), [])

    def test_attribution(self):
        rows = json.loads(run("--json"))
        for group in json.loads(run("--summary", "--json")):
            options = [r for r in rows if r["operation"] == group["operation"]]
            for key in ("origin", "baseline"):
                self.assertEqual(set(group[key + "s"]), {r[key] for r in options})
        self.assertTrue(all("zuse" not in r["baseline"].lower() for r in rows))
        for r in rows:
            if r["method"] == "dependency":
                self.assertEqual(r["origin"], "Third-party")
            if r["method"] == "patch":
                self.assertTrue(r["origin"].startswith("Zuse"))
        self.assertIn(b"Baseline", run("--operation", "lz4"))
        self.assertIn(b"Third-party", run("--html", "--operation", "lz4"))

    def test_bundles(self):
        catalog = json.loads(run("--catalog"))
        self.assertEqual(catalog["bundles"]["ztext"]["itoa"], "zuse::ztext::itoa")
        for feature in catalog["bundles"]:
            rows = json.loads(run("--json", "--bundle", feature))
            self.assertTrue(rows)
            self.assertEqual(rows, [r for r in catalog["optimizations"] if r["bundle"] == feature])
            if feature == "zsort":
                self.assertTrue(all(r["area"] == "algorithms" for r in rows))

    def test_export(self):
        self.assertEqual(run("--catalog"), (ROOT / "optimizations.json").read_bytes())
        data = json.loads(run("--catalog"))
        self.assertFalse(data["policy"]["auto_apply"])
        rows = data["optimizations"]
        self.assertEqual(rows, json.loads(run("--json")))
        self.assertEqual({r["area"] for r in rows}, {"algorithms", "build", "crates", "systems"})
        for row in rows:
            for key in ("origin", "baseline", "operation", "change", "verify", "source", "signals", "check", "evidence"):
                self.assertTrue(row[key])
            path = row["source"].split("/blob/main/")[1].split("#")[0]
            self.assertTrue((ROOT / path).is_file(), path)

    def test_routing(self):
        routes = json.loads(run("--profiles", "--json"))
        self.assertEqual(len(routes), 92)
        self.assertEqual(sum(v["action"] == "benchmark_candidate" for v in routes.values()), 32)
        for key in ("utf8/variable_ascii", "sort/clustered83x11", "decimal/round", "search/forward/16"):
            route = routes[key]
            self.assertEqual(route["action"], "benchmark_candidate")
            self.assertEqual(route["runtime"], "zuse::routing::" + key.split("/")[0])
            self.assertEqual(route["passed"], 6)
        for key in ("utf8/variable_languages", "utf8/ascii16", "sort/tiny", "decimal/full", "search/collision/16"):
            self.assertEqual(routes[key]["action"], "prefer_control")
        self.assertEqual(json.loads(run("--route", "unknown", "--json"))["unknown"]["action"], "keep_original")
        self.assertIn(b"zuse::routing::sort", run("--route", "sort/clustered83x11"))
        self.assertIn(b"smoothutf8", run("--route", "utf8/variable_languages"))
        self.assertIn(b"sort/clustered83x11", run("--html"))
        self.assertEqual({k: v for row in json.loads(run("--bundle", "phase3", "--json"))
                          for k, v in row["profiles"].items()}, routes)

    def test_project_routes(self):
        with tempfile.TemporaryDirectory() as tmp:
            project = Path(tmp)
            (project / "Cargo.toml").write_text("[workspace]\n")
            (project / "main.rs").write_text("rows.sort_unstable(); let ok = std::str::from_utf8(x).is_ok();")
            found = json.loads(run("--project", project, "--bundle", "phase3", "--json"))
            self.assertEqual({r["operation"] for r in found}, {"byte-sort", "utf8"})
            self.assertTrue(all(r["locations"] and r["profiles"] for r in found))

    def test_project(self):
        with tempfile.TemporaryDirectory() as tmp:
            project = Path(tmp)
            (project / "Cargo.toml").write_text('[package]\nname="example"\nversion="0.1.0"\n')
            (project / "src").mkdir()
            code = project / "src/lib.rs"
            code.write_text("""pub fn first(mut rows: Vec<u64>) -> Vec<u64> {
    rows.sort_by_key(|v| *v);
    rows.into_iter().take(10).collect()
}
""")
            (project / "target").mkdir()
            skipped = project / "target/private.rs"
            skipped.write_text("serde_json::from_slice(hidden_data)")
            if sys.platform != "win32":
                (project / "src/link.rs").symlink_to(skipped)
            before = code.read_bytes()
            result = json.loads(run("--project", project, "--json"))
            summary = json.loads(run("--project", project, "--summary", "--json"))
            hit = next(g for g in summary if g["operation"] == "pagination")
            self.assertEqual(hit["locations"][0]["file"], "src/lib.rs")
            self.assertNotIn("profiles", hit)
            self.assertEqual(before, code.read_bytes())
            self.assertFalse((project / "Cargo.lock").exists())
            self.assertFalse(any(r["operation"] == "typed-json" for r in result))
            self.assertTrue(any(r["area"] == "build" for r in result))
            page = [r for r in result if r["operation"] == "pagination"]
            self.assertTrue({"std", "dependency", "zuse"} <= {r["method"] for r in page})
            self.assertTrue(any(h["line"] == 2 and h["file"] == "src/lib.rs"
                                for row in page for h in row["locations"]))
            (project / "Cargo.lock").write_text('[[package]]\nname="serde_json"\nversion="1.0.157"\n')
            paths = json.loads(run("--project", project, "--query", "typed-json", "--json"))
            self.assertEqual({r["method"] for r in paths}, {"keep", "zuse-feature"})
            self.assertTrue(all(r["locked_versions"] == {"serde_json": ["1.0.157"]} for r in paths))
            self.assertEqual(json.loads(run("--query", "no-such-workload", "--json")), [])


if __name__ == "__main__":
    unittest.main()
