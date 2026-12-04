#!/usr/bin/env python3
"""Apply the pre-registered scoring and prune rule.

Usage: score.py <grade_dir> <judge.json> <key.csv> <out.md>
Per run (0-10): 5*probe_pass/probe_total + 1*regression_ok + 0.5*invariants_ok
                + 0.5*fmt_ok + judge (0-3, mean of judge samples)
S(cond) = mean over tasks of median over replicates.
Rule: B's extra text kept iff S(B)-S(C) >= 2.0; A's extra text kept iff
S(A)-S(B) >= 2.0 and S(A)-S(C) >= 2.0. Otherwise deleted.
"""
import csv, json, os, statistics, sys

THRESHOLD = 2.0


def run_score(g, j):
    probe = 5 * g["probe_pass"] / g["probe_total"]
    return round(probe + g["regression_ok"] + 0.5 * g["invariants_ok"] + 0.5 * g["fmt_ok"] + j, 3)


def main():
    grade_dir, judge_path, key_path, out = sys.argv[1:5]
    judge = json.load(open(judge_path))
    key = {r[0]: (r[1], r[2], r[3]) for r in csv.reader(open(key_path))}
    rows, table = [], {}
    for rid, (cond, task, rep) in sorted(key.items(), key=lambda kv: kv[1]):
        gp = os.path.join(grade_dir, rid, "grade.json")
        if not os.path.exists(gp) or rid not in judge:
            continue
        g = json.load(open(gp))
        s = run_score(g, judge[rid]["judge"])
        table.setdefault((cond, task), []).append(s)
        rows.append((cond, task, rep, rid, g, judge[rid]["judge"], s))

    S = {}
    for cond in "ABC":
        meds = [statistics.median(table[(cond, t)]) for t in ("t1", "t2") if (cond, t) in table]
        S[cond] = round(sum(meds) / len(meds), 3) if meds else float("nan")
    keep_B = S["B"] - S["C"] >= THRESHOLD
    keep_A = S["A"] - S["B"] >= THRESHOLD and S["A"] - S["C"] >= THRESHOLD

    with open(out, "w") as f:
        f.write("| cond | task | rep | id | probes | reg | inv | fmt | tamper | judge | score |\n")
        f.write("|---|---|---|---|---|---|---|---|---|---|---|\n")
        for cond, task, rep, rid, g, j, s in rows:
            f.write(f"| {cond} | {task} | {rep} | {rid} | {g['probe_pass']}/{g['probe_total']} | "
                    f"{g['regression_ok']} | {g['invariants_ok']} | {g['fmt_ok']} | "
                    f"{g['guardrail_tamper']} | {j:.2f} | {s:.2f} |\n")
        f.write("\n| cond | t1 median | t2 median | S |\n|---|---|---|---|\n")
        for cond in "ABC":
            m = [statistics.median(table.get((cond, t), [float('nan')])) for t in ("t1", "t2")]
            f.write(f"| {cond} | {m[0]:.2f} | {m[1]:.2f} | {S[cond]:.2f} |\n")
        f.write(f"\nS(B)-S(C) = {S['B'] - S['C']:+.2f} -> domain docs {'KEEP' if keep_B else 'DELETE'}\n")
        f.write(f"S(A)-S(B) = {S['A'] - S['B']:+.2f}, S(A)-S(C) = {S['A'] - S['C']:+.2f} -> "
                f"A-only text {'KEEP' if keep_A else 'DELETE'}\n")
    print(open(out).read())


if __name__ == "__main__":
    main()
