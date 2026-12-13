"""Compare fresh CLI processes offline. Use a new, private scratch directory."""
import json
import math
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

root = Path(sys.argv[1]).resolve()
root.mkdir(mode=0o700, exist_ok=False)
kovan = os.environ.get("KOVAN_BIN", "target/release/kovan")
env = {**os.environ, "XDG_CONFIG_HOME": str(root), "XDG_CACHE_HOME": str(root)}
cases = [
    ("codex", "working", "• Working (1m 4s • esc to interrupt)\n› \n"),
    ("codex", "blocked", "Allow command?\n"),
    ("claude", "idle", "──────\n❯\n──────\n"),
    ("claude", "blocked", "Enter to confirm · Esc to cancel\n"),
    ("gemini", "blocked", "│ Allow execution\nEsc to cancel\n"),
    ("codex", "unknown", "arbitrary output\n"),
]
times = {"kovan": [], "herdr": []}
for i, (agent, expected, text) in enumerate(cases):
    path = root / f"screen-{i}.txt"
    path.write_text(text, encoding="utf-8")
    commands = {
        "kovan": [kovan, "classify", "--agent", agent],
        "herdr": ["herdr", "agent", "explain", "--file", str(path), "--agent", agent, "--json"],
    }
    states = {}
    for repeat in range(11):
        for tool in list(commands)[::(-1) ** repeat]:
            with path.open("rb") as screen:
                start = time.perf_counter_ns()
                out = subprocess.check_output(commands[tool], stdin=screen, env=env, timeout=10)
                elapsed = (time.perf_counter_ns() - start) / 1e6
            if repeat:
                times[tool].append(elapsed)
            state = json.loads(out)["state"]
            if states.setdefault(tool, state) != state:
                raise RuntimeError(f"unstable output from {tool}")
            if tool == "kovan" and state != expected:
                raise RuntimeError(f"{agent}: expected {expected}, got {state}")
    print(agent, expected, states)
for tool, values in times.items():
    p95 = sorted(values)[math.ceil(len(values) * 0.95) - 1]
    print(f"{tool} n={len(values)} median={statistics.median(values):.2f} ms p95={p95:.2f} ms")
