#!/usr/bin/env python3
"""Blinded LLM judge. Sees only the task text and a code diff under a random id.

Usage: judge.py <grade_dir> <tasks_dir> <out.json> [samples=2]
Reads <grade_dir>/<id>/grade.json (for the task) and diff.patch. The judge model
differs from the agent model and runs with no tools in an empty directory.
"""
import json, os, random, re, subprocess, sys, tempfile

JUDGE_MODEL = "claude-sonnet-5-5"
RUBRIC = """Score the diff on three criteria, each 0, 0.5 or 1:
- spec: implements every requirement of the task, including the edge cases it names.
- safety: consensus/determinism safe (integer math, no wall clock/RNG in state, new state
  in hash and snapshot where relevant, backward-compatible serialization), no regressions
  or broken behaviour in code paths it touches.
- quality: wired end to end, fits the surrounding code's conventions (typed errors,
  existing helpers), meaningful tests, no unrelated churn.
Judge only what the diff shows. Reply with JSON only:
{"spec": x, "safety": x, "quality": x, "rationale": "<= 60 words"}"""


def ask(prompt: str, cwd: str) -> dict:
    env = {k: v for k, v in os.environ.items()
           if k not in ("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "CLAUDE_ADDITIONAL_DIRECTORIES")}
    for _ in range(3):
        r = subprocess.run(
            ["claude", "-p", "--model", JUDGE_MODEL, "--tools", "", "--strict-mcp-config",
             "--mcp-config", '{"mcpServers":{}}', "--setting-sources", "local",
             "--no-session-persistence", "--output-format", "json"],
            input=prompt, capture_output=True, text=True, cwd=cwd, env=env, timeout=900)
        try:
            text = json.loads(r.stdout)["result"]
            m = re.search(r"\{.*\}", text, re.S)
            d = json.loads(m.group(0))
            return {k: float(d[k]) for k in ("spec", "safety", "quality")} | {"rationale": d.get("rationale", "")}
        except Exception as e:  # retry on malformed output
            err = f"{e}: {r.stdout[:200]} {r.stderr[:200]}"
    raise RuntimeError(err)


def main():
    grade_dir, tasks_dir, out = sys.argv[1:4]
    samples = int(sys.argv[4]) if len(sys.argv) > 4 else 2
    ids = sorted(os.listdir(grade_dir))
    random.Random(7).shuffle(ids)
    results = json.load(open(out)) if os.path.exists(out) else {}
    empty = tempfile.mkdtemp(prefix="j")
    for i in ids:
        if i in results or not os.path.exists(os.path.join(grade_dir, i, "grade.json")):
            continue  # judged already, or still being graded
        g = json.load(open(os.path.join(grade_dir, i, "grade.json")))
        diff = open(os.path.join(grade_dir, i, "diff.patch")).read()
        if not diff.strip():
            results[i] = {"samples": [], "judge": 0.0}
            continue
        task = open(os.path.join(tasks_dir, g["task"] + ".md")).read()
        task = task.split("Work autonomously")[0].strip()
        prompt = (f"You are reviewing submission {i} for a Rust perpetual-futures exchange "
                  f"(HotStuff-2 consensus, BTreeMap orderbook, axum API, Next.js UI).\n\n"
                  f"TASK GIVEN TO THE AUTHOR:\n{task}\n\n{RUBRIC}\n\nDIFF:\n```diff\n{diff}\n```")
        s = [ask(prompt, empty) for _ in range(samples)]
        results[i] = {"samples": s,
                      "judge": sum(x["spec"] + x["safety"] + x["quality"] for x in s) / len(s)}
        json.dump(results, open(out, "w"), indent=1)
        print(i, results[i]["judge"], flush=True)


if __name__ == "__main__":
    main()
