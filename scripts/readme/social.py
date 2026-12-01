#!/usr/bin/env python3
"""Draws the GitHub social preview in docs/img from the harness results in results/."""

import os
import shutil
import subprocess
import sys

sys.dont_write_bytecode = True

from charts import HISTORY_SIZE, LIGHT, OUT, PROFILES, SERIES, results_in_order, run

W, H = 1280, 640
PAD = 72
FONT = 'Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif'
C = LIGHT

PANEL_X = 600
PANEL_W = W - PAD - PANEL_X


def text(x, y, s, size, fill, weight=400, anchor="start", extra=""):
    return (f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" font-weight="{weight}" fill="{fill}" '
            f'text-anchor="{anchor}" {extra}>{s}</text>')


def stat(y, value, label):
    return [
        text(PAD, y, value, 44, C["ink"], 700, extra='letter-spacing="-1"'),
        text(PAD, y + 26, label, 18, C["ink-2"]),
    ]


def legend(y, items):
    widths = [17 + int(7.9 * len(name)) for name, _ in items]
    x = PANEL_X + PANEL_W - sum(widths) - 22 * (len(items) - 1)
    out = []
    for (name, color), width in zip(items, widths):
        out.append(f'<rect x="{x}" y="{y - 10}" width="11" height="11" rx="2" fill="{C[color]}"/>')
        out.append(text(x + 17, y, name, 14, C["ink-2"]))
        x += width + 22
    return out


def bars(data, top, height):
    size = data["max_size"]
    out = [text(PANEL_X, top, f"F1 by profile, {size // 1_000_000}M records", 18, C["ink"], 600)]
    out += legend(top, [("errata", "rust"), ("exact name + DOB", "base")])
    base_y = top + height
    plot_h = height - 56
    out.append(f'<line x1="{PANEL_X}" x2="{PANEL_X + PANEL_W}" y1="{base_y}" y2="{base_y}" stroke="{C["axis"]}"/>')
    group = PANEL_W / len(PROFILES)
    bar = 34
    for i, profile in enumerate(PROFILES):
        cx = PANEL_X + group * (i + 0.5)
        for j, (resolver, color) in enumerate([("errata", "rust"), ("exact-name-dob", "base")]):
            f1 = run(data, resolver, profile, size)["quality"]["f1"]
            h = plot_h * f1
            x = cx - bar - 2 + j * (bar + 4)
            y = base_y - h
            out.append(f'<path d="M{x},{base_y} V{y + 4} Q{x},{y} {x + 4},{y} H{x + bar - 4} '
                       f'Q{x + bar},{y} {x + bar},{y + 4} V{base_y} Z" fill="{C[color]}"/>')
            if resolver == "errata":
                out.append(text(x + bar / 2, y - 8, f"{f1:.3f}", 14, C["ink"], 600, "middle"))
        out.append(text(cx, base_y + 22, profile, 15, C["ink-2"], anchor="middle"))
    return out


def lines(history, top, height):
    out = [text(PANEL_X, top, f"F1 per commit, {len(history)} commits", 18, C["ink"], 600)]
    out += legend(top, [(p, SERIES[p]) for p in PROFILES])
    plot_top, plot_bot = top + 24, top + height
    lo = 0.8

    def to_y(f1):
        return plot_bot - (plot_bot - plot_top) * (max(f1, lo) - lo) / (1 - lo)

    for t in (0.8, 0.9, 1.0):
        y = to_y(t)
        out.append(f'<line x1="{PANEL_X + 32}" x2="{PANEL_X + PANEL_W}" y1="{y:.1f}" y2="{y:.1f}" '
                   f'stroke="{C["axis"] if t == lo else C["grid"]}"/>')
        out.append(text(PANEL_X + 24, y + 5, f"{t:.1f}", 13, C["ink-2"], anchor="end"))
    n = len(history)
    x0, x1 = PANEL_X + 32, PANEL_X + PANEL_W
    for p in PROFILES:
        pts = []
        for i, (_, d) in enumerate(history):
            f1 = run(d, "errata", p, HISTORY_SIZE)["quality"]["f1"]
            pts.append((x0 + (x1 - x0) * i / (n - 1), to_y(f1)))
        path = " ".join(f"{'M' if i == 0 else 'L'}{x:.1f},{y:.1f}" for i, (x, y) in enumerate(pts))
        out.append(f'<path d="{path}" fill="none" stroke="{C[SERIES[p]]}" stroke-width="2.5" '
                   f'stroke-linejoin="round" stroke-linecap="round"/>')
    return out


def social(latest, history):
    size = latest["max_size"]
    errata = [run(latest, "errata", p, size) for p in PROFILES]
    base = [run(latest, "exact-name-dob", p, size) for p in PROFILES]
    mean_f1 = sum(r["quality"]["f1"] for r in errata) / len(errata)
    lift = mean_f1 / (sum(r["quality"]["f1"] for r in base) / len(base))
    rate = min(r["perf"]["records_per_sec"] for r in errata)

    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" '
        f'font-family=\'{FONT}\' role="img" aria-label="errata: Entity resolution engine">',
        f'<rect width="{W}" height="{H}" fill="#ffffff"/>',
        f'<rect x="0" y="0" width="{W}" height="16" fill="{C["rust"]}"/>',
        text(PAD, 168, "errata", 112, C["ink"], 700, extra='letter-spacing="-4"'),
        text(PAD, 216, "Entity resolution engine", 32, C["ink-2"], 500),
        text(PAD, 256, "written in Rust", 32, C["ink-2"], 500),
    ]
    parts += stat(350, f"{mean_f1:.3f}", f"mean F1 across 4 profiles, {size // 1_000_000}M records")
    parts += stat(444, f"{lift:.1f}×", "the F1 of exact name + DOB matching")
    parts += stat(538, f"{rate / 1000:,.0f}k/s", "records resolved, slowest profile")
    parts.append(f'<line x1="{PANEL_X - 40}" x2="{PANEL_X - 40}" y1="{PAD}" y2="{H - PAD}" stroke="{C["grid"]}"/>')
    parts += bars(latest, PAD + 24, 250)
    parts += lines(history, 400, H - PAD - 400)
    parts.append("</svg>")
    return "\n".join(parts)


def main():
    results = list(results_in_order())
    if not results:
        sys.exit("no results found")
    latest = results[-1][1]
    measured = [(s, d) for s, d in results if all(run(d, "errata", p, HISTORY_SIZE) for p in PROFILES)]
    svg_path = os.path.join(OUT, "social.svg")
    png_path = os.path.join(OUT, "social.png")
    with open(svg_path, "w") as f:
        f.write(social(latest, measured) + "\n")
    print(os.path.join("docs", "img", "social.svg"))
    if shutil.which("rsvg-convert"):
        subprocess.run(["rsvg-convert", "-w", str(W), "-h", str(H), "-o", png_path, svg_path], check=True)
        print(os.path.join("docs", "img", "social.png"))


if __name__ == "__main__":
    main()
