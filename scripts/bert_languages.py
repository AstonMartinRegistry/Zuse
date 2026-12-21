"""Recompute the language table using paired medians. Run with --check to verify the checked-in report."""
import argparse
import csv
from pathlib import Path
from statistics import geometric_mean, median

ROOT = Path(__file__).resolve().parents[1]
SAMPLES = ROOT / "docs" / "samples"
MODELS = ("bert", "minilm", "mbert-cased", "mbert-uncased")


def scores(model):
    trials = {}
    with (SAMPLES / f"{model}-v1.csv").open(newline="") as file:
        for row in csv.DictReader(file):
            idx, order, pair = (int(row[k]) for k in ("file_id", "order", "round"))
            if row["group"] == "books" and model in ("bert", "minilm") and 32 <= idx <= 36:
                continue
            assert row["group"] == ("locales" if idx <= 20 else "wiki")
            stock, patched = int(row["released_ns"]), int(row["development_ns"])
            assert stock > 0 and patched > 0 and (idx, order, pair) not in trials
            trials[idx, order, pair] = stock / patched
    assert len(trials) == 31 * 2 * 6
    return {i: [median(trials[i, o, r] for r in range(1, 7)) for o in (1, 2)]
            for i in range(1, 32)}


def format_pair(values):
    return " / ".join(f"{v:.2f}×" for v in values)


def table():
    with (SAMPLES / "bert-languages.csv").open(newline="") as file:
        inputs = list(csv.DictReader(file))
    assert [int(t["file_id"]) for t in inputs] == list(range(1, 32))
    assert len({t["locale"] for t in inputs}) == 31
    assert sum(int(t["rows"]) for t in inputs) == 123907
    assert inputs[19]["locale"] == "zh_TW" and int(inputs[19]["rows"]) == 3923
    columns = [scores(model) for model in MODELS]
    lines = ["| Language | Rows | BERT uncased | MiniLM | mBERT cased | mBERT uncased |",
             "|:--|--:|--:|--:|--:|--:|"]
    for i, item in enumerate(inputs, 1):
        if i in (1, 21):
            group = "Locale text" if i == 1 else "Wikipedia"
            lines.append(f"| **{group}** | | | | | |")
        label = item["language"]
        cells = [label, f"{int(item['rows']):,}", *(format_pair(col[i]) for col in columns)]
        lines.append("| " + " | ".join(cells) + " |")
    means = [format_pair(map(geometric_mean, zip(*col.values()))) for col in columns]
    lines.append("| **All 31 files** | 123,907 | " + " | ".join(means) + " |")
    return "\n".join(lines)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    if parser.parse_args().check:
        assert table() in (ROOT / "ztoken" / "LANGUAGES.md").read_text()
        print("Verified 31 files across four models and two orders.")
    else:
        print(table())
