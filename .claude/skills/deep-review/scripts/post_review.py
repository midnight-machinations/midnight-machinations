#!/usr/bin/env python3
"""Post deep-review findings as one GitHub PR review with inline comments.

Usage:
  post_review.py <pr> --review <review.json> --diff <diff.patch> --commit <sha> [--dry-run]

review.json:
  {"body": "<review summary, markdown>",
   "comments": [{"path": "server/src/x.rs", "line": 120, "start_line": 115,
                 "body": "<markdown>"}, ...]}
  start_line is optional (for a multi-line range).

diff.patch is `git diff origin/<base>...<sha>`, the same diff GitHub shows
for the PR at <sha>. GitHub rejects the whole review if any comment points
at a line outside the diff, so such comments are moved into the review body
under "Outside the diff" instead of being dropped. The review is always
posted with event COMMENT: it neither approves nor requests changes.

With --dry-run, prints the payload instead of posting it.
"""
import argparse
import json
import re
import subprocess
import sys

MARKER = "<!-- deep-review-review -->"
HUNK = re.compile(r"^@@ -\d+(?:,\d+)? \+(\d+)(?:,\d+)? @@")


def commentable_lines(diff_text):
    """Map path -> {line: hunk index} for lines on the new side of the diff."""
    lines, path, new, hunk = {}, None, 0, 0
    for raw in diff_text.splitlines():
        if raw.startswith("diff --git "):
            path = None
        elif raw.startswith("+++ "):
            target = raw[4:].strip()
            path = None if target == "/dev/null" else re.sub(r"^b/", "", target)
            if path is not None:
                lines.setdefault(path, {})
        elif path is None or raw.startswith("--- "):
            continue
        elif m := HUNK.match(raw):
            new, hunk = int(m.group(1)), hunk + 1
        elif raw.startswith(("+", " ")):
            lines[path][new] = hunk
            new += 1
    return lines


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("pr", type=int)
    ap.add_argument("--review", required=True)
    ap.add_argument("--diff", required=True)
    ap.add_argument("--commit", required=True)
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    with open(args.review, encoding="utf-8") as f:
        review = json.load(f)
    with open(args.diff, encoding="utf-8", errors="replace") as f:
        in_diff = commentable_lines(f.read())

    inline, outside = [], []
    for c in review.get("comments", []):
        hunks = in_diff.get(c["path"], {})
        line, start = c["line"], c.get("start_line")
        if line not in hunks:
            where = f"{start}-{line}" if start else f"{line}"
            outside.append(f"- **`{c['path']}:{where}`** {c['body'].strip()}")
            continue
        item = {"path": c["path"], "line": line, "side": "RIGHT", "body": c["body"]}
        if start and start < line and hunks.get(start) == hunks[line]:
            item.update(start_line=start, start_side="RIGHT")
        inline.append(item)

    body = review.get("body", "").strip()
    if outside:
        body += "\n\n### Outside the diff\n\n" + "\n".join(outside)
    body = f"{body}\n\n{MARKER}"

    payload = {"commit_id": args.commit, "event": "COMMENT", "body": body, "comments": inline}
    print(f"{len(inline)} inline comments, {len(outside)} moved to the body.", file=sys.stderr)
    if args.dry_run:
        print(json.dumps(payload, indent=2))
        return

    res = subprocess.run(
        ["gh", "api", "--method", "POST", f"repos/{{owner}}/{{repo}}/pulls/{args.pr}/reviews",
         "--input", "-", "--jq", ".html_url"],
        input=json.dumps(payload), text=True, capture_output=True)
    if res.returncode != 0:
        sys.exit(f"Posting the review failed:\n{res.stderr}{res.stdout}")
    print(res.stdout.strip())


if __name__ == "__main__":
    main()
