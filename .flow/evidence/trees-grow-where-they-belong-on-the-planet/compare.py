"""The rule's answers with and without soil beside what really grows there.

    uv run --with pandas --no-project python -I compare.py TRUTH.csv WITHOUT-ANSWERS.csv WITH-ANSWERS.csv

A place may have many lines, one for each soil found there; they are averaged.
"""
import sys

import pandas as pd

OURS = ["European beech", "Norway spruce", "Scots pine", "Silver birch", "Oregon white oak"]
truth = pd.read_csv(sys.argv[1]).set_index("place")


def cover(path):
    asked = pd.read_csv(path)
    parts = pd.DataFrame({s: asked[f"{s} part"] * asked["cover"] for s in OURS})
    return parts.groupby(asked["place"]).mean()


def overlap(ours, real):
    real = real.reindex(ours.index).fillna(0.0)
    return float(pd.concat([ours / ours.sum(), real / real.sum()], axis=1).min(axis=1).sum())


def said(row):
    largest = row[row > 0.005].sort_values(ascending=False)
    return ", ".join(f"{s.split()[-1]} {100 * v:.0f}" for s, v in largest.items())


answers = [cover(p) for p in sys.argv[2:4]]
totals, right = {}, {}
for place, row in truth.iterrows():
    line = []
    real = pd.to_numeric(row.drop(["ground", "right if this leads"])).dropna()
    for k, answer in enumerate(answers):
        ours = answer.loc[place]
        good = row["right if this leads"]
        verdict = "open" if pd.isna(good) else "right" if ours.idxmax() in good.split(";") else "wrong"
        right.setdefault((row["ground"], k), []).append(verdict)
        fits = overlap(ours, real) if len(real) else float("nan")
        totals.setdefault((row["ground"], k), []).append(fits)
        line.append(f"{said(ours)} [{verdict}, {fits:.2f}]")
    print(f"{place} ({row['ground']}): {line[0]}  ->  {line[1]}")
for ground in ["poor", "other", "open"]:
    for k, name in enumerate(["without", "with"]):
        mean = pd.Series(totals[ground, k]).mean()
        print(f"{ground}, {name} soil: {right[ground, k].count('right')} right of {len(right[ground, k])}, overlap {mean:.3f}")
for k, name in enumerate(["without", "with"]):
    every = pd.Series([v for (_, n), all_ in totals.items() if n == k for v in all_])
    print(f"all {every.count()} with figures, {name} soil: overlap {every.mean():.4f}")
