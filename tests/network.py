"""Opt-in acceptance test for one local socket and two trusted SSH lab endpoints."""

import argparse
import json
import os
from pathlib import Path
import re
import secrets
import shlex
import shutil
import subprocess
import tempfile
import time
import tomllib


NAMES = ("local", "east", "west")
NAME = re.compile(r"[a-zA-Z0-9_][a-zA-Z0-9_-]{0,47}")
ALIAS = re.compile(r"[a-zA-Z0-9][a-zA-Z0-9_.-]{0,253}")
PROGRAM = re.compile(r"/[a-zA-Z0-9_./+-]+")


def check(ok, message):
    if not ok:
        raise RuntimeError(message)


def load(path):
    config = tomllib.loads(path.read_text(encoding="utf-8"))
    rows = config["machine"]
    check(all(m.get("input") is True for m in rows), "explicit input required for isolated test hosts")
    hosts = {m["name"]: m for m in rows}
    check(len(rows) == 3 and set(hosts) == set(NAMES), "expected local, east, west")
    check(
        set(hosts["local"]) == {"name", "socket", "input"}, "expected an isolated local socket"
    )
    sock = Path(hosts["local"]["socket"])
    check(sock.is_absolute() and sock.is_socket(), "local socket unavailable")
    for name in ("east", "west"):
        m = hosts[name]
        check(
            set(m) <= {"name", "server", "ssh", "program", "input"}, "unexpected machine field"
        )
        check(
            ALIAS.fullmatch(m["ssh"]) and NAME.fullmatch(m["server"]),
            "invalid endpoint",
        )
        check(m["server"] not in {"default", "kovan"}, "use a dedicated test server")
        if "program" in m:
            check(PROGRAM.fullmatch(m["program"]), "invalid remote executable")
    check(
        hosts["east"]["ssh"].lower() != hosts["west"]["ssh"].lower() or hosts["east"]["server"] != hosts["west"]["server"],
        "duplicate SSH destination",
    )
    return hosts


def until(predicate, description, timeout=20):
    end = time.monotonic() + timeout
    while not predicate():
        if time.monotonic() >= end:
            raise TimeoutError(description)
        time.sleep(0.12)


class Lab:
    def __init__(self, args, cfg):
        self.hosts = load(args.hosts)
        self.remote = {"east": args.east_tmux, "west": args.west_tmux}
        for exe in self.remote.values():
            check(
                exe == "tmux" or PROGRAM.fullmatch(exe),
                "expected tmux or absolute path",
            )
        self.cfg = cfg
        self.bin = str(
            Path(os.environ.get("KOVAN_BIN", "target/debug/kovan")).resolve(strict=True)
        )
        self.root = Path(tempfile.mkdtemp(prefix="kv-net-")).resolve()
        self.display = self.root / "display.sock"
        self.file = self.root / "hosts.toml"
        shutil.copyfile(args.hosts, self.file)
        check(load(self.file) == self.hosts, "host configuration changed")
        self.ssh = self.root / "ssh-config"
        self.env = dict(
            os.environ,
            TMUX_TMPDIR=str(self.root),
            KOVAN_SSH_CONFIG=str(self.ssh),
            TERM="xterm-256color",
            SHELL="/bin/sh",
            XDG_STATE_HOME=str(self.root / "state"),
        )
        for var in ("TMUX", "TMUX_PANE"):
            self.env.pop(var, None)
        self.prefix = secrets.token_hex(3)
        self.expected = {name: "" for name in NAMES}
        self.pins = {}
        if self.cfg:
            self.routes(True)
        else:
            self.env.pop("KOVAN_SSH_CONFIG", None)

    def routes(self, online):
        if not self.cfg:
            return
        # Only the desk sees the outage. Keep the verifier's SSH route independent.
        override = (
            ""
            if online
            else f"Host {self.hosts['west']['ssh']}\n  ProxyCommand /bin/false\n"
        )
        stage = self.root / "next"
        stage.write_text(
            override + "Host *\n  ControlMaster no\n  ControlPath none\n"
            f'  Include "{self.cfg}"\n',
            encoding="utf-8",
        )
        stage.replace(self.ssh)

    def command(self, argv, *, partial=False):
        result = subprocess.run(
            argv,
            env=self.env,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=18,
            text=True,
        )
        check(
            result.returncode != 0 if partial else result.returncode == 0,
            f"unexpected exit {result.returncode} from {Path(argv[0]).name}: {result.stderr[:240]}",
        )
        return result.stdout.rstrip("\n")

    def view(self, *args):
        return self.command(["tmux", "-S", str(self.display), *args])

    def source(self, name, *args):
        m = self.hosts[name]
        if name == "local":
            return self.command(["tmux", "-S", m["socket"], *args])
        remote = shlex.join([self.remote[name], "-L", m["server"], *args])
        return self.command(
            [
                "ssh",
                *(["-F", str(self.cfg)] if self.cfg else []),
                "-T",
                "-o",
                "BatchMode=yes",
                "-o",
                "ConnectTimeout=4",
                "--",
                m["ssh"],
                remote,
            ]
        )

    def verify_source(self, name, attached):
        fmt = "#{session_name} #{pane_id} #{pane_pid} #{pane_current_command} #{@kovan-name}"
        fields = self.source(name, "list-panes", "-a", "-F", fmt).split()
        check(
            len(fields) == 5
            and fields[:2] == ["studio", "%0"]
            and fields[2] == str(self.pins[name]["pid"])
            and Path(fields[3]).name == "cat"
            and fields[4] == "kv-" + name,
            f"{name}: expected the original private cat fixture",
        )
        clients = self.source(name, "list-clients", "-F", "#{client_pid}").splitlines()
        check(len(clients) == int(attached), f"{name}: unexpected attachment count")
        text = self.source(name, "capture-pane", "-p", "-t", "%0")
        check(
            text == self.expected[name], f"{name}: missing, repeated or misrouted input"
        )

    def inventory(self, outage=False):
        data = json.loads(
            self.command(
                [self.bin, "machines", str(self.file), "--json"], partial=outage
            )
        )
        check(
            data["complete"] == (not outage) and len(data["machines"]) == 3,
            "inventory status",
        )
        for item in data["machines"]:
            name = item["machine"]
            if outage and name == "west":
                check(
                    not item["online"] and item["panes"] == [], "west should be offline"
                )
                continue
            check(
                item["online"] and len(item["panes"]) == 1,
                f"{name}: not a dedicated server",
            )
            row = item["panes"][0]
            pin = row["pin"]
            check(
                row["session"] == "studio"
                and row["name"] == "kv-" + name
                and row["available"]
                and pin["pane"] == 0
                and not row["task"],
                f"{name}: expected a blank, labeled test pane %0",
            )
            check(self.pins.setdefault(name, pin) == pin, f"{name}: target changed")
        check(set(self.pins) == set(NAMES), "missing endpoint")

    def visible(self, *strings):
        def matches():
            screen = self.view("capture-pane", "-p", "-t", "=display:")
            return all(s in screen for s in strings)

        until(matches, "display missing " + ", ".join(strings))

    def keys(self, *keys):
        # All test input goes to the temporary display running KOVAN.
        self.view("send-keys", "-t", "=display:", *keys)

    def exercise(self, name, step):
        self.keys("F9")
        time.sleep(0.15)
        self.keys("/", "kv-" + name)
        self.visible("/ kv-" + name)
        self.keys("Enter")
        until(
            lambda: bool(self.source(name, "list-clients", "-F", "#{client_pid}")),
            f"{name}: attach timeout",
        )
        self.verify_source(name, True)
        marker = f"{self.prefix}-{name}-{step}"
        self.keys("-l", marker)
        self.expected[name] += marker
        self.visible("KOVAN", marker)
        for host in NAMES:
            self.verify_source(host, host == name)
        print(
            f"PASS {step}: {name} received one marker, other two unchanged", flush=True
        )

    def run(self):
        self.inventory()
        for name in NAMES:
            self.verify_source(name, False)
        print("PASS three isolated studio/%0 sources ready", flush=True)
        self.view(
            "-f",
            "/dev/null",
            "new-session",
            "-d",
            "-s",
            "display",
            "-x",
            "156",
            "-y",
            "34",
            "/usr/bin/env",
            "-u",
            "TMUX",
            "-u",
            "TMUX_PANE",
            "timeout",
            "600",
            self.bin,
            "desk",
            "--machines",
            str(self.file),
        )
        try:
            self.visible("kv-local", "kv-east", "kv-west")
            self.exercise("west", 1)
            self.exercise("local", 2)
            if not self.cfg:
                input("Take the isolated west endpoint offline, then press Enter. ")
            self.routes(False)
            self.visible("OFFLINE", "kv-east", "kv-local")
            self.inventory(outage=True)
            self.exercise("east", 3)
            self.exercise("local", 4)
            if not self.cfg:
                input("Restore the west endpoint, then press Enter. ")
            self.routes(True)
            self.visible("kv-west", "kv-east", "kv-local")
            self.inventory()
            self.exercise("west", 5)
            self.keys("F9")
            time.sleep(0.15)
            self.keys("q")
            until(
                lambda: not self.source("west", "list-clients", "-F", "#{client_pid}"),
                "desk did not detach",
            )
        finally:
            self.routes(True)
        self.inventory()
        for name in NAMES:
            self.verify_source(name, False)
        print(
            "PASS 5/5 markers, pinned sources intact, route restored, all clients detached"
        )


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("hosts", type=Path)
    p.add_argument(
        "--run",
        action="store_true",
        required=True,
        help="type markers into disposable fixtures",
    )
    p.add_argument("--east-tmux", default="tmux")
    p.add_argument("--west-tmux", default="tmux")
    p.add_argument("--manual-outage", action="store_true",
                   help="use normal SSH routes and pause twice for the operator")
    args = p.parse_args()
    if args.manual_outage:
        Lab(args, None).run()
        return
    cfg = os.environ.get("KOVAN_SSH_CONFIG", "")
    check(
        PROGRAM.fullmatch(cfg) and Path(cfg).is_file(),
        "set KOVAN_SSH_CONFIG to a trusted absolute path",
    )
    Lab(args, cfg).run()


if __name__ == "__main__":
    main()
