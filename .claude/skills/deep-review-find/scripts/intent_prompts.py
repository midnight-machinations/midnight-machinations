#!/usr/bin/env python3
"""Print the user's own prompts from Claude Code sessions that ran on a branch.

Usage: intent_prompts.py <branch> [--max-chars N] [--max-prompts N]

Searches ~/.claude/projects/*/*.jsonl for sessions whose messages carry
"gitBranch": <branch>, and prints only typed user prompts (not tool results,
not system reminders), truncated, oldest session first. This keeps the
original intent available without reading whole transcripts.
"""
import argparse
import glob
import json
import os
import sys


def prompt_text(message):
    content = message.get("content")
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        parts = [c.get("text", "") for c in content
                 if isinstance(c, dict) and c.get("type") == "text"]
        return "\n".join(p for p in parts if p)
    return ""


def is_noise(text):
    t = text.lstrip()
    return (not t
            or t.startswith("<system-reminder>")
            or t.startswith("<command-")
            or t.startswith("<local-command")
            or t.startswith("[Request interrupted"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("branch")
    ap.add_argument("--max-chars", type=int, default=1500)
    ap.add_argument("--max-prompts", type=int, default=6)
    args = ap.parse_args()

    needle = f'"gitBranch":"{args.branch}"'
    files = []
    for path in glob.glob(os.path.expanduser("~/.claude/projects/*/*.jsonl")):
        try:
            with open(path, encoding="utf-8", errors="replace") as f:
                if needle in f.read():
                    files.append(path)
        except OSError:
            continue
    files.sort(key=os.path.getmtime)

    if not files:
        print(f"No Claude Code sessions found for branch {args.branch!r}.")
        return

    for path in files:
        prompts = []
        with open(path, encoding="utf-8", errors="replace") as f:
            for line in f:
                try:
                    entry = json.loads(line)
                except json.JSONDecodeError:
                    continue
                if (entry.get("type") != "user" or entry.get("isSidechain")
                        or entry.get("gitBranch") != args.branch):
                    continue
                text = prompt_text(entry.get("message") or {})
                if is_noise(text):
                    continue
                prompts.append((entry.get("timestamp", "?"), text))
                if len(prompts) >= args.max_prompts:
                    break
        if not prompts:
            continue
        print(f"## Session {os.path.basename(path)}")
        for ts, text in prompts:
            if len(text) > args.max_chars:
                text = text[:args.max_chars] + " […truncated]"
            print(f"- [{ts}] {text}\n")


if __name__ == "__main__":
    sys.exit(main())
