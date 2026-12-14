"""Exercise the installed keyboard UI and event stream using a fresh synthetic profile."""

import fcntl
import json
import os
from pathlib import Path
import pty
import select
import struct
import subprocess
import sys
import tempfile
import termios
import time


def read_frame(fd, timeout=15):
    data = bytearray()
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if not select.select([fd], [], [], 0.15 if data else timeout)[0]:
            break
        chunk = os.read(fd, 32768)
        if not chunk:
            break
        data.extend(chunk)
    assert data, "Timed out waiting for the next screen"
    return data


def interactive(binary, env, cwd):
    master, slave = pty.openpty()
    try:
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 32, 92, 0, 0))
        initial = termios.tcgetattr(slave)
        with subprocess.Popen(
            [binary, "ui"], env=env, cwd=cwd, stdin=slave, stdout=slave, stderr=slave,
            start_new_session=True,
        ) as child:
            try:
                assert b"Taller Demo" in read_frame(master)
                enter, f2, f3, f5 = b"\r", b"\x1bOQ", b"\x1bOR", b"\x1b[15~"
                for key in [b"f", f2, enter, f5, f3, enter, f5, enter]:
                    os.write(master, key)
                    frame = read_frame(master)
                assert b"100.00" in frame and b"borrador" in frame
                os.write(master, b"s")
                assert b"0001-00000001" in read_frame(master)
                os.write(master, b"\x03")
                assert child.wait(timeout=10) == 0
                assert b"\x1b[?1049l" in read_frame(master)
                assert termios.tcgetattr(slave) == initial
            finally:
                if child.poll() is None:
                    child.kill()
    finally:
        os.close(master)
        os.close(slave)


def next_event(stream):
    assert select.select([stream], [], [], 10)[0], "Timed out waiting for an event"
    return json.loads(stream.readline())


def check(binary, cwd):
    env = {
        **os.environ, "TERM": "xterm-256color", "NO_COLOR": "1",
        "ARCA_HOME": str(cwd / "state"), "ARCA_KEY_HOME": str(cwd / "keys"),
    }
    env.pop("ARCA_CONSOLE", None)

    def run(*args):
        return json.loads(subprocess.check_output(
            [binary, "--json", *args], env=env, cwd=cwd, stdin=subprocess.DEVNULL, timeout=15
        ))

    assert run("init", "--demo")["environment"] == "sandbox"
    interactive(binary, env, cwd)
    rows = run("invoice", "list")["rows"]
    assert len(rows) == 1 and rows[0]["total"] == "100.00" and rows[0]["state"] == "simulated"
    with subprocess.Popen(
        [binary, "--json", "logs", "--follow", "--limit", "1"],
        env=env, cwd=cwd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
    ) as follow:
        try:
            event = next_event(follow.stdout)
            assert event["action"] == "invoice.create"
            run("templates", "add", "sample", "sample", "1.00")
            update = next_event(follow.stdout)
            assert update["seq"] == event["seq"] + 1 and update["action"] == "templates"
        finally:
            follow.terminate()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without Python optimization")
    with tempfile.TemporaryDirectory() as directory:
        check(Path(sys.argv[1]).resolve(strict=True), Path(directory).resolve())
    print("Confirmed interactive invoicing, terminal cleanup and cross-process event delivery")
