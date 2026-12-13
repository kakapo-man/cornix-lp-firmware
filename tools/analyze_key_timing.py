#!/usr/bin/env python3
"""Find late key events in a log from Measure-KeyTiming.ps1.

Windows cannot see when a key was physically pressed, so delays are inferred:
  late release   a letter held >= 300 ms (fast typing is normally well below that)
  late press     a hold under 20 ms: the press arrived almost together with its release
  burst          4+ key changes arriving within 5 ms of each other, after a wait
  double press   the same key pressed again under 30 ms after its release
"""
import argparse
import csv
from collections import defaultdict
from datetime import datetime, timedelta
from statistics import median

LONG, SHORT, DOUBLE, JOIN, BURST = 300, 20, 30, 5, 4


def load(path):
    with open(path, encoding="utf-8") as f:
        start = datetime.fromisoformat(f.readline().split("=", 1)[1].strip())
        rows = list(csv.DictReader(f))
    for r in rows:
        r["t"] = float(r["t_ms"])
    return start, sorted(rows, key=lambda r: r["t"])


def percentile(values, q):
    return sorted(values)[min(len(values) - 1, int(len(values) * q))]


def analyze(events):
    presses, order = {}, []
    for e in events:
        if e["action"] == "down":
            p = dict(id=e["press"], side=e["side"], kind=e["class"], down=e["t"], up=None,
                     repeats=0, same=e["same_as_previous"] == "1")
            presses[e["press"]] = p
            order.append(p)
        elif e["press"] in presses:
            if e["action"] == "up":
                presses[e["press"]]["up"] = e["t"]
            else:
                presses[e["press"]]["repeats"] += 1

    found = []
    changes = [e for e in events if e["action"] in ("down", "up")]
    for previous, p in zip([None] + order, order):
        if p["kind"] != "char":
            continue
        if p["same"] and previous["up"] and 0 <= p["down"] - previous["up"] < DOUBLE:
            found.append((p["down"], "double press", p["side"], f"{p['down'] - previous['up']:.0f} ms after release"))
        if p["up"] is None:
            continue
        hold = p["up"] - p["down"]
        if hold >= LONG:
            other = {"L": "R", "R": "L"}.get(p["side"])
            # Exclude the end, where a recovered link delivers everything at once.
            during = [e for e in changes if p["down"] < e["t"] < p["up"] - JOIN and e["press"] != p["id"]]
            same_n = sum(e["side"] == p["side"] for e in during)
            other_n = sum(e["side"] == other for e in during) if other else 0
            found.append((p["down"], "late release", p["side"],
                          f"held {hold:.0f} ms, {p['repeats']} repeats; meanwhile same half {same_n}, other half {other_n} events"))
        elif hold < SHORT:
            found.append((p["down"], "late press", p["side"], f"held only {hold:.1f} ms"))

    group = []
    groups = []
    for e in changes:
        if group and e["t"] - group[-1]["t"] > JOIN:
            groups.append(group)
            group = []
        group.append(e)
    if group:
        groups.append(group)
    for before, g in zip([None] + groups, groups):
        if len(g) >= BURST:
            wait = g[0]["t"] - before[-1]["t"] if before else 0
            found.append((g[0]["t"], "burst", "".join(sorted({e["side"] for e in g} - {"-"})) or "-",
                          f"{len(g)} changes at once after {wait:.0f} ms of silence"))
    return order, sorted(found)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("log")
    ap.add_argument("--max-events", type=int, default=60)
    args = ap.parse_args()
    start, rows = load(args.log)
    clock = lambda t: (start + timedelta(milliseconds=t)).strftime("%H:%M:%S.%f")[:-3]

    print("Link changes (checked every 0.2 s):")
    for r in rows:
        if r["action"] == "link":
            print(f"  {clock(r['t'])}  {r['device']:<7} {r['class']}")

    by_device = defaultdict(list)
    for r in rows:
        if r["action"] != "link":
            by_device[r["device"]].append(r)
    for device, events in by_device.items():
        presses, found = analyze(events)
        print(f"\n== {device}: {len(presses)} presses, "
              f"max wait inside Windows {max(int(e['queued_ms']) for e in events)} ms (clock step ~16 ms)")
        print(f"{'half':<5}{'letters':>8}{'median':>8}{'p95':>7}{'p99':>7}{'max':>8}"
              f"{'late rel':>10}{'late press':>12}{'double':>8}")
        for side in "LR":
            holds = [p["up"] - p["down"] for p in presses
                     if p["kind"] == "char" and p["side"] == side and p["up"] is not None]
            if not holds:
                continue
            count = lambda kind: sum(f[1] == kind and f[2] == side for f in found)
            print(f"{side:<5}{len(holds):>8}{median(holds):>8.0f}{percentile(holds, .95):>7.0f}"
                  f"{percentile(holds, .99):>7.0f}{max(holds):>8.0f}"
                  f"{count('late release'):>10}{count('late press'):>12}{count('double press'):>8}")
        print(f"bursts: {sum(f[1] == 'burst' for f in found)}")
        for t, kind, side, detail in found[:args.max_events]:
            print(f"  {clock(t)}  {kind:<13}{side:<3} {detail}")
        if len(found) > args.max_events:
            print(f"  ... {len(found) - args.max_events} more (use --max-events)")


if __name__ == "__main__":
    main()
