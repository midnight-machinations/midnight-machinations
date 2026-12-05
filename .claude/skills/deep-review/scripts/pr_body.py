#!/usr/bin/env python3
"""Read and rewrite the deep-review parts of a PR description.

  pr_body.py extract <body.md>
      Print the current Deep Review section (without markers), or nothing.

  pr_body.py apply <body.md> --section <section.md> --stamp "<text>" [--keep N]
      Print the new body: the Deep Review section replaced with the contents
      of section.md (an empty file removes it), followed by the run-stamp
      block with "<text>" appended as a new line (newest last, at most N
      lines kept, default 5).

The section and stamp sit at the very bottom of the body, between HTML
comment markers, so re-runs replace them instead of duplicating them. A
hand-written "## Deep Review" heading without markers is also recognized
and replaced (up to the next "## " heading).
"""
import argparse
import re
import sys

SEC_START, SEC_END = "<!-- deep-review:start -->", "<!-- deep-review:end -->"
STAMP_START, STAMP_END = "<!-- deep-review-stamp:start -->", "<!-- deep-review-stamp:end -->"


def cut(body, start, end):
    """Remove a marked block; return (body_without_block, inner_text or None)."""
    i = body.find(start)
    if i < 0:
        return body, None
    j = body.find(end, i)
    if j < 0:
        sys.exit(f"Found {start} without {end}; fix the PR body by hand.")
    inner = body[i + len(start):j]
    return body[:i] + body[j + len(end):], inner


def cut_unmarked_section(body):
    m = re.search(r"^## Deep Review[ \t]*$", body, re.M)
    if not m:
        return body, None
    rest = body[m.end():]
    n = re.search(r"^## ", rest, re.M)
    stop = m.end() + (n.start() if n else len(rest))
    return body[:m.start()] + body[stop:], body[m.start():stop]


def split(body):
    body = body.replace("\r\n", "\n")
    body, stamp = cut(body, STAMP_START, STAMP_END)
    body, section = cut(body, SEC_START, SEC_END)
    if section is None:
        body, section = cut_unmarked_section(body)
    return body.rstrip(), (section or "").strip(), (stamp or "").strip()


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    ex = sub.add_parser("extract")
    ex.add_argument("body")
    ap_apply = sub.add_parser("apply")
    ap_apply.add_argument("body")
    ap_apply.add_argument("--section", required=True)
    ap_apply.add_argument("--stamp", required=True)
    ap_apply.add_argument("--keep", type=int, default=5)
    args = ap.parse_args()

    with open(args.body, encoding="utf-8") as f:
        rest, section, stamp = split(f.read())

    if args.cmd == "extract":
        if section:
            print(section)
        return

    with open(args.section, encoding="utf-8") as f:
        new_section = f.read().strip()
    if new_section and not new_section.startswith("## Deep Review"):
        new_section = "## Deep Review\n\n" + new_section

    lines = [l for l in stamp.splitlines() if l.strip()]
    lines.append(f"<sub>{args.stamp}</sub><br>")
    lines = lines[-args.keep:]

    out = [rest] if rest else []
    if new_section:
        out.append(f"{SEC_START}\n{new_section}\n{SEC_END}")
    out.append(f"{STAMP_START}\n" + "\n".join(lines) + f"\n{STAMP_END}")
    print("\n\n".join(out))


if __name__ == "__main__":
    main()
