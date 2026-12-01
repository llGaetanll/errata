#!/usr/bin/env python3
"""Draws the README charts in docs/img from the harness results in results/."""

import json
import math
import os
import subprocess
import sys

ROOT = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
OUT = os.path.join(ROOT, "docs", "img")
PROFILES = ["clean", "mixed", "lookalike", "noisy"]
HISTORY_SIZE = 100000
MAX_COMMITS = 50

LIGHT = {"ink": "#0b0b0b", "ink-2": "#52514e", "grid": "#e4e3df", "axis": "#b9b8b2",
         "s1": "#2a78d6", "s2": "#eb6834", "s3": "#1baf7a", "s4": "#eda100", "base": "#a5a49e", "rust": "#dea584"}


def rules(c):
    out = [
        f".title {{ fill: {c['ink']}; }}",
        f".sub, .tick {{ fill: {c['ink-2']}; }}",
        f".label {{ fill: {c['ink']}; }}",
        f".grid {{ stroke: {c['grid']}; }}",
        f".axis {{ stroke: {c['axis']}; }}",
    ]
    for k in ("s1", "s2", "s3", "s4", "base", "rust"):
        out.append(f".f-{k} {{ fill: {c[k]}; }} .l-{k} {{ stroke: {c[k]}; }}")
    return "\n".join(out)


STYLE = f"""<style>
svg {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; }}
.title {{ font-size: 15px; font-weight: 600; }}
.sub {{ font-size: 12px; }}
.tick, .label {{ font-size: 11px; }}
.sha {{ font-size: 10px; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }}
.grid, .axis {{ stroke-width: 1; }}
{rules(LIGHT)}
</style>"""

SERIES = {name: f"s{i + 1}" for i, name in enumerate(PROFILES)}

W, H = 960, 420
LEFT, RIGHT, TOP, BOTTOM = 56, 24, 64, 44
SHA_BOTTOM = 76


def results_in_order():
    shas = subprocess.check_output(
        ["git", "-C", ROOT, "log", "--first-parent", "--format=%H", "--reverse"], text=True
    ).split()
    for sha in shas:
        path = os.path.join(ROOT, "results", f"{sha}.json")
        if os.path.exists(path):
            with open(path) as f:
                yield sha, json.load(f)


def run(data, resolver, profile, size):
    for r in data["runs"]:
        if r["resolver"] == resolver and r["profile"] == profile and r["size"] == size:
            return r
    return None


def svg(title, sub, body, legend):
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" '
        f'viewBox="0 0 {W} {H}" role="img" aria-label="{title}">',
        STYLE,
        f'<rect width="{W}" height="{H}" fill="#ffffff"/>',
        f'<text class="title" x="{LEFT}" y="24">{title}</text>',
        f'<text class="sub" x="{LEFT}" y="42">{sub}</text>',
    ]
    x = W - RIGHT
    for name, color in reversed(legend):
        x -= int(6.2 * len(name)) + 32
        parts.append(f'<rect class="f-{color}" x="{x}" y="15" width="10" height="10" rx="2"/>')
        parts.append(f'<text class="tick" x="{x + 14}" y="24">{name}</text>')
    parts += body
    parts.append("</svg>")
    return "\n".join(parts)


def y_axis(lo, hi, ticks, fmt, bottom=BOTTOM):
    plot_h = H - TOP - bottom
    out = []
    for t in ticks:
        y = TOP + plot_h * (1 - (t - lo) / (hi - lo))
        out.append(f'<line class="grid" x1="{LEFT}" x2="{W - RIGHT}" y1="{y:.1f}" y2="{y:.1f}"/>')
        out.append(f'<text class="tick" x="{LEFT - 8}" y="{y + 4:.1f}" text-anchor="end">{fmt(t)}</text>')
    out.append(f'<line class="axis" x1="{LEFT}" x2="{W - RIGHT}" y1="{H - bottom}" y2="{H - bottom}"/>')
    return out


def line(points, color):
    d = " ".join(f"{'M' if i == 0 else 'L'}{x:.1f},{y:.1f}" for i, (x, y) in enumerate(points))
    return f'<path d="{d}" fill="none" class="l-{color}" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>'


def quality_chart(data):
    size = data["max_size"]
    plot_w, plot_h = W - LEFT - RIGHT, H - TOP - BOTTOM
    body = y_axis(0, 1, [0, 0.25, 0.5, 0.75, 1.0], lambda t: f"{t:.2f}")
    group = plot_w / len(PROFILES)
    bar = 28
    for i, profile in enumerate(PROFILES):
        cx = LEFT + group * (i + 0.5)
        for j, (resolver, color) in enumerate([("errata", "rust"), ("exact-name-dob", "base")]):
            f1 = run(data, resolver, profile, size)["quality"]["f1"]
            h = plot_h * f1
            x = cx - bar - 1 + j * (bar + 2)
            y = H - BOTTOM - h
            body.append(
                f'<path d="M{x},{H - BOTTOM} V{y + 4} Q{x},{y} {x + 4},{y} H{x + bar - 4} '
                f'Q{x + bar},{y} {x + bar},{y + 4} V{H - BOTTOM} Z" class="f-{color}"><title>{resolver}, {profile}: F1 {f1:.4f}</title></path>'
            )
            if resolver == "errata":
                body.append(f'<text class="label" x="{x + bar / 2}" y="{y - 6}" text-anchor="middle">{f1:.3f}</text>')
        body.append(f'<text class="tick" x="{cx}" y="{H - BOTTOM + 18}" text-anchor="middle">{profile}</text>')
    return svg(
        "Match quality by dataset profile",
        f"Pairwise F1 on {size:,} synthetic records, commit {data['sha'][:7]}",
        body,
        [("errata", "rust"), ("exact name + DOB", "base")],
    )


def commit_chart(history, metric, hi, step, fmt, title, sub, shas):
    bottom = SHA_BOTTOM if shas else BOTTOM
    plot_w = W - LEFT - RIGHT
    series = {p: [metric(run(d, "errata", p, HISTORY_SIZE)) for _, d in history] for p in PROFILES}
    body = y_axis(0, hi, [i * step for i in range(int(round(hi / step)) + 1)], fmt, bottom)
    n = len(history)

    def xy(i, value):
        return LEFT + plot_w * i / (n - 1), TOP + (H - TOP - bottom) * (1 - value / hi)

    if shas:
        for i, (sha, _) in enumerate(history):
            x, _ = xy(i, 0)
            y = H - bottom + 12
            body.append(f'<text class="tick sha" x="{x:.1f}" y="{y}" text-anchor="end" transform="rotate(-45 {x:.1f} {y})">{sha[:7]}</text>')
    for p in PROFILES:
        pts = [xy(i, v) for i, v in enumerate(series[p])]
        body.append(line(pts, SERIES[p]))
        for (x, y), (sha, _), v in zip(pts, history, series[p]):
            body.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="6" fill="transparent"><title>{p}, {sha[:7]}: {fmt(v)}</title></circle>')
    return svg(title, sub, body, [(p, SERIES[p]) for p in PROFILES])


def accuracy_chart(history):
    return commit_chart(
        history, lambda r: r["quality"]["f1"], 1.0, 0.25, lambda t: f"{t:.2f}",
        "Accuracy per commit",
        f"Pairwise F1 on {HISTORY_SIZE:,} records, all {len(history)} measured commits through {history[-1][0][:7]}",
        shas=False,
    )


def speed_chart(history):
    rate = lambda r: r["perf"]["records_per_sec"]
    values = [rate(run(d, "errata", p, HISTORY_SIZE)) for _, d in history for p in PROFILES]
    hi = math.ceil(max(values) / 200000) * 200000
    return commit_chart(
        history, rate, hi, 200000, lambda t: f"{t / 1000:,.0f}k",
        "Speed per commit",
        f"Records resolved per second on {HISTORY_SIZE:,} records, last {len(history)} commits on generator {history[-1][1]['generator']}",
        shas=True,
    )


def main():
    results = list(results_in_order())
    if not results:
        sys.exit("no results found")
    latest = results[-1][1]
    measured = [(s, d) for s, d in results if all(run(d, "errata", p, HISTORY_SIZE) for p in PROFILES)]
    recent = [(s, d) for s, d in measured if d.get("generator") == latest["generator"]][-MAX_COMMITS:]
    os.makedirs(OUT, exist_ok=True)
    for name, text in [
        ("quality.svg", quality_chart(latest)),
        ("accuracy.svg", accuracy_chart(measured)),
        ("speed.svg", speed_chart(recent)),
    ]:
        with open(os.path.join(OUT, name), "w") as f:
            f.write(text + "\n")
        print(os.path.join("docs", "img", name))


if __name__ == "__main__":
    main()
