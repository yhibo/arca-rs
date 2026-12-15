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


def demo(master, cwd):
    assert b"Taller Demo" in read_frame(master)
    enter, f2, f3, f5 = b"\r", b"\x1bOQ", b"\x1bOR", b"\x1b[15~"
    for key in [b"f", f2, enter, f5, f3, enter, f5, enter]:
        os.write(master, key)
        frame = read_frame(master)
    assert b"100.00" in frame and b"borrador" in frame
    # Both shortcuts return to the same review, without saving the sale.
    for shortcut, filename in [(b"j", "review.json"), (b"p", "preview.pdf")]:
        os.write(master, shortcut)
        read_frame(master)
        if shortcut == b"p":
            os.write(master, enter)
            read_frame(master)
        file = cwd / filename
        os.write(master, b"\x1b[200~" + os.fsencode(file) + b"\x1b[201~")
        read_frame(master)
        os.write(master, f5)
        assert b"borrador" in read_frame(master)
        assert file.stat().st_mode & 0o077 == 0
        if shortcut == b"p":
            assert file.read_bytes().startswith(b"%PDF-")
        else:
            payload = json.loads(file.read_bytes())
            assert payload["number"] == 1 and "confirmation" not in payload
        assert not json.loads((cwd / "state" / "workspace.json").read_bytes())["profiles"]["Taller Demo"]["invoices"]
    os.write(master, b"s")
    assert b"0001-00000001" in read_frame(master)


def promote(master, cwd):
    # Neither profile has credentials, so both must stop at the WSAA guide.
    assert "HOMOLOGACIÓN".encode() in read_frame(master)
    os.write(master, b"f")
    assert b"Acceso  /  WSAA" in read_frame(master)
    os.write(master, b"\x1b")
    read_frame(master)
    os.write(master, b"hp")
    assert "Nuevo perfil de producción".encode() in read_frame(master)
    os.write(master, b"Comercio\r8\r")
    assert "Pasar a PRODUCCIÓN".encode() in read_frame(master)
    os.write(master, b"s")
    assert "Producción · perfil nuevo y activo".encode() in read_frame(master)
    os.write(master, b"\rf")
    assert b"Acceso  /  WSAA" in read_frame(master)
    os.write(master, b"v")
    frame = read_frame(master)
    assert b"Certificado PEM" in frame and b"Cifrada" in frame

    # Invalid synthetic data fails during local parsing, before creating a client.
    for name in ("invalid-certificate", "invalid-key"):
        path = cwd / name
        path.write_bytes(b"not a credential")
        path.chmod(0o600)
        os.write(master, b"\x1b[200~" + os.fsencode(path) + b"\x1b[201~\r")
        read_frame(master)
    os.write(master, b"\x1b[15~")
    assert b"Vincular certificado y clave" in read_frame(master)
    os.write(master, b"s")
    assert "Contraseña oculta".encode() in read_frame(master)
    marker = b"ui-no-echo-" + os.urandom(12).hex().encode()
    os.write(master, marker)
    assert not select.select([master], [], [], 0.2)[0], "Hidden input wrote to the terminal"
    os.write(master, b"\r")
    frame = read_frame(master)
    assert b"No se pudo validar el certificado" in frame and marker not in frame
    assert all(marker not in path.read_bytes() for path in cwd.rglob("*") if path.is_file())


def interactive(binary, env, cwd, scenario):
    master, slave = pty.openpty()
    try:
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 32, 92, 0, 0))
        initial = termios.tcgetattr(slave)
        with subprocess.Popen(
            [binary, "ui"], env=env, cwd=cwd, stdin=slave, stdout=slave, stderr=slave,
            start_new_session=True,
        ) as child:
            try:
                scenario(master)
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

    synthetic = run("init", "--demo")
    assert synthetic["environment"] == "sandbox"
    interactive(binary, env, cwd, lambda fd: demo(fd, cwd))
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

    run("init", "--profile", "Ensayo", "--issuer", str(synthetic["issuer"]),
        "--point", "8", "--class", "C", "--env", "homologation")
    run("contacts", "add", "Muestra", "0", "5")
    run("templates", "add", "Prueba", "Muestra", "1.00")
    interactive(binary, env, cwd, lambda master: promote(master, cwd))
    live = run("summary")
    assert live["profile"] == "Comercio" and live["environment"] == "production"
    assert live["issuer"] == synthetic["issuer"] and live["point_of_sale"] == 8
    assert live["credentials_configured"] is False
    assert live["invoice_count"] == live["contact_count"] == live["template_count"] == 0
    practice = run("--profile", "Ensayo", "summary")
    assert practice["environment"] == "homologation" and not practice["credentials_configured"]
    assert practice["contact_count"] == practice["template_count"] == 1
    assert practice["invoice_count"] == 0
    assert run("--profile", "Taller Demo", "summary")["invoice_count"] == 1


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without Python optimization")
    with tempfile.TemporaryDirectory() as directory:
        check(Path(sys.argv[1]).resolve(strict=True), Path(directory).resolve())
    print("Confirmed interactive invoicing, profile isolation, terminal cleanup and cross-process events")
