#!/usr/bin/env python3
"""Transcript audit: what text did each run actually open, and did anything leak?

Usage: audit.py <work_dir> <key.csv> <out.json>
"""
import csv, json, os, re, sys
from collections import Counter

TEXT_RE = re.compile(r"(CLAUDE\.md|\.claude/|README[^/\s]*\.md|ROADMAP\.md|SKILL\.md|references/[A-Z]+\.md)")


def audit(run_dir):
    root = os.path.join(run_dir, "hyperlicked")
    out = {"opened_text": Counter(), "skills_invoked": [], "auto_loaded": Counter(),
           "outside_paths": [], "tools": Counter(), "denied": 0, "hook_injections": 0}
    path = os.path.join(run_dir, "transcript.jsonl")
    if not os.path.exists(path):
        return out | {"missing": True}
    for line in open(path):
        try:
            e = json.loads(line)
        except json.JSONDecodeError:
            continue
        t = e.get("type")
        if t == "system" and e.get("subtype") == "init":
            out["init_skills"] = e.get("skills", [])
            out["init_agents"] = e.get("agents", [])
            out["init_commands"] = e.get("slash_commands", [])
        if t == "result":
            out |= {k: e.get(k) for k in ("total_cost_usd", "num_turns", "duration_ms", "is_error")}
            out["usage"] = e.get("usage")
        if "SKILL ACTIVATION CHECK" in line:
            out["hook_injections"] += 1
        if t in ("user", "system") or (t == "attachment"):
            for m in re.findall(r"Contents of ([^\s\"\\]*CLAUDE\.md)", line):
                out["auto_loaded"][m.replace(root, ".")] += 1
            if "permission" in line.lower() and "denied" in line.lower():
                out["denied"] += 1
        if t != "assistant":
            continue
        for c in e.get("message", {}).get("content", []):
            if c.get("type") != "tool_use":
                continue
            name, inp = c.get("name"), c.get("input", {})
            out["tools"][name] += 1
            if name == "Skill":
                out["skills_invoked"].append(inp.get("skill") or inp.get("command"))
            blob = json.dumps(inp)
            for p in re.findall(r"/(?:home|tmp|root|mnt|opt)[^\s\"'`]*", blob):
                if not p.startswith((run_dir, "/root/.cargo", "/root/.bun", "/opt/", "/tmp/claude-0/s/")) \
                        or p.startswith(("/tmp/claude-0/s/382863761851/scratchpad/eval",
                                         "/tmp/claude-0/s/382863761851/scratchpad/trees",
                                         "/tmp/claude-0/s/382863761851/scratchpad/ref",
                                         "/tmp/claude-0/s/382863761851/scratchpad/grade")):
                    if not p.startswith(run_dir):
                        out["outside_paths"].append(p[:160])
            target = inp.get("file_path") or inp.get("path") or inp.get("pattern") or inp.get("command") or ""
            if name in ("Read", "Grep", "Glob", "Bash") and TEXT_RE.search(str(target)):
                key = str(target).replace(root + "/", "")
                out["opened_text"][f"{name}:{key[:120]}"] += 1
    return out


def main():
    work, key, dst = sys.argv[1:4]
    rows = {r[0]: r for r in csv.reader(open(key))}
    res = {}
    for rid, (_, cond, task, rep, _) in rows.items():
        a = audit(os.path.join(work, rid))
        a = {k: (dict(v) if isinstance(v, Counter) else v) for k, v in a.items()}
        res[rid] = {"cond": cond, "task": task, "rep": rep} | a
    json.dump(res, open(dst, "w"), indent=1)


if __name__ == "__main__":
    main()
