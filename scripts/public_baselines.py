"""Verify paired comparisons published in the Crate Map."""
import csv
from pathlib import Path
from statistics import median

docs = Path(__file__).resolve().parents[1] / "docs"
samples = docs / "samples/router"
catalog = (docs / "ROUTER.md").read_text()


def rows(file):
    with (samples / file).open() as stream:
        return list(csv.DictReader(stream))


def paired(data, base, trial, expected=24):
    assert len(data) == expected and len({(v.get("input"), v["round"]) for v in data}) == expected
    assert all(min(int(v[base]), int(v[trial])) > 0 for v in data)
    return median(int(v[base]) / int(v[trial]) for v in data)


def check(workload, values, count):
    assert len(values) == count
    result = f"{min(values):.2f}–{max(values):.2f}×"
    row, = [s for s in catalog.splitlines() if f"· {workload}]" in s]
    assert result in row, (workload, result)
    print(workload, result)


lz4 = []
for run in ["forward", "reverse"]:
    data = rows(f"lz4-paired/{run}.csv")
    assert len(data) == 96
    for source in ["csv", "paths"]:
        for n in ["128", "4096"]:
            case = [v for v in data if v["input"] == source and v["size"] == n]
            assert sum(v["native_first"] == "true" for v in case) == 12
            lz4.append(paired(case, "flex_ns", "lz4_ns"))
check("Warm raw LZ4 blocks", lz4, 8)

repeated, unique, first_page = [], [], []
read_until, bstr = [], []
for index, run in enumerate(["results", "repeat"], 1):
    data = rows(f"matched-f5a22f8/read{index}.csv")
    inputs = {v["input"] for v in data}
    assert len(inputs) == 5 and all(sum(v["input"] == name for v in data) == 24 for name in inputs)
    read_until.append(paired(data, "std_ns", "zio_ns", 120))
    bstr.append(paired(data, "bstr_ns", "zio_ns", 120))
    data = rows(f"matched-f5a22f8/map{index}.csv")
    for n in ["128", "4096", "65536"]:
        case = [v for v in data if v["distinct"] == n]
        target = unique if n == "65536" else repeated
        target.append(paired(case, "std_ns", "hashbrown_ns"))
    data = rows(f"pages/{run}.csv")
    for kind in ["wide", "ties"]:
        case = [v for v in data if v["offset"] == "0" and v["keys"] == kind]
        first_page.append(paired(case, "prefix_ns", "itertools_ns"))
check("Warm lines, 64 KiB buffer", read_until, 2)
reader_row, = [s for s in catalog.splitlines() if "· Warm lines, 64 KiB buffer]" in s]
for ratio in bstr:
    assert f"{ratio:.2f}× vs bstr" in reader_row
check("Repeated string keys", repeated, 4)
check("Repeated string keys", unique, 2)
check("First 50 of 50,000 u64 keys", first_page, 4)

for match, name in [("suffix", "One .rs suffix rule"), ("contains", "Single fixed substring")]:
    values = []
    for run in ["first", "second"]:
        data = rows(f"literals/{run}.csv")
        for source in ["paths.txt", "held.txt"]:
            case = [v for v in data if v["case"] == match and v["data"] == source
                    and v["mode"] == "default"]
            values.append(paired(case, "globset_ns", "direct_ns", 20))
    check(name, values, 4)

for driver, case, first, base, units, label in [
    ("io8", "line/oui/7-false", "bstr", "std", 1_000_000, "ms"),
    ("map8", "string/oui/registry", "probe", "entry", 1000, "µs"),
    ("text8", "append/u32", "itoa", "write", 1000, "µs"),
]:
    values = {first: [], base: []}
    for order in ["forward", "reverse"]:
        with (docs / f"samples/coverage/api/{driver}-{order}.csv").open() as stream:
            for key, method, _, ns in csv.reader(stream):
                if key == case and method in values:
                    values[method].append(int(ns))
    assert all(len(v) == 24 for v in values.values())
    fmt = ".2f" if label == "ms" else ".0f"
    result = " vs ".join(f"{median(v)/units:{fmt}} {label}" for v in values.values())
    assert result in catalog, result
    print(case, result)
