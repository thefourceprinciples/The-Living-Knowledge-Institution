"""Local single-writer queue and read-only steward console projection."""
import argparse
import html
import json
from pathlib import Path
from orchestrator import start, step, inspect, control, mandate


def run_queue(directory):
    """Process at most one supplied entry per ready mission, in stable order."""
    directory = Path(directory)
    outcomes = []
    for path in sorted(directory.glob("*.mission.json")):
        try:
            view = inspect(path)
            if view["mission"]["state"] != "ready":
                continue
            source = Path(str(path) + ".input.json")
            if not source.exists():
                outcomes.append({"mission": path.name, "status": "waiting_for_input"})
                continue
            step(path, json.loads(source.read_text(encoding="utf-8")))
            outcomes.append({"mission": path.name, "status": "completed"})
        except (ValueError, KeyError, OSError) as exc:
            outcomes.append({"mission": path.name, "status": "hold_required",
                             "reason": str(exc)})
    return outcomes


def render(directory):
    """Read-only local console; all source text is escaped."""
    rows = []
    for path in sorted(Path(directory).glob("*.mission.json")):
        try:
            view = inspect(path)
            m = view["mission"]
            rows.append("<article><h2>" + html.escape(m["id"]) + "</h2><p>" +
                        html.escape(m["state"]) + " · Review pending</p><pre>" +
                        html.escape(json.dumps(view, indent=2, ensure_ascii=False)) +
                        "</pre></article>")
        except (ValueError, KeyError, OSError) as exc:
            rows.append("<article>HOLD: " + html.escape(path.name + ": " + str(exc)) +
                        "</article>")
    return ("<!doctype html><html lang='en'><meta charset='utf-8'>"
            "<title>LKI Steward Console</title><body><h1>LKI Steward Console</h1>"
            "<p>Local prototype · read only · no approval authority</p>" +
            ("".join(rows) or "<p>No missions.</p>") + "</body></html>")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--directory", default="missions")
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("create")
    p.add_argument("name")
    p.add_argument("topic")
    p = sub.add_parser("control")
    p.add_argument("name")
    p.add_argument("action", choices=["hold", "resume"])
    sub.add_parser("tick")
    p = sub.add_parser("console")
    p.add_argument("output")
    args = parser.parse_args()
    root = Path(args.directory)
    if args.command in ("create", "control"):
        if not args.name or any(c not in
            "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-"
            for c in args.name):
            parser.error("invalid mission name")
        path = root / (args.name + ".mission.json")
        if args.command == "create":
            start(path, mandate(args.name, args.topic, 1))
        else:
            control(path, args.action)
    elif args.command == "tick":
        print(json.dumps(run_queue(root), indent=2))
    else:
        Path(args.output).write_text(render(root), encoding="utf-8")


if __name__ == "__main__":
    main()
