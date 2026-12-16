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


def read_frame(fd, timeout=15, *, until=None):
    data = bytearray()
    deadline = time.monotonic() + timeout
    while (remaining := deadline - time.monotonic()) > 0:
        # A command can draw a progress screen before it asks for input. A
        # quiet PTY between those writes does not mean that the prompt is ready.
        if until is not None and until in data:
            break
        wait = remaining if until is not None or not data else min(remaining, 0.15)
        if not select.select([fd], [], [], wait)[0]:
            break
        chunk = os.read(fd, 32768)
        if not chunk:
            break
        data.extend(chunk)
    assert data, "Timed out waiting for the next screen"
    if until is not None and until not in data:
        progress = b"Vinculando con WSAA" in data
        invalid = b"No se pudo validar el certificado" in data
        raise AssertionError(
            f"Missing screen marker {until!r} (progress={progress}, validation_error={invalid})"
        )
    return data


def send(master, keys, expected):
    os.write(master, keys)
    frame = read_frame(master)
    assert expected in frame, f"Missing screen marker {expected!r}"
    return frame


def welcome(master):
    frame = read_frame(master)
    assert b"38;2;" in frame and b"48;2;" in frame
    assert "Configurar producción".encode() in frame
    os.write(master, b"\x0b")  # Ctrl+K opens the local action finder.
    assert b"Buscar acciones" in read_frame(master)
    os.write(master, b"\x1b[200~homologacion\x1b[201~")
    assert "Guía de homologación".encode() in read_frame(master)
    os.write(master, b"\r")
    assert b"Perfil de prueba" in read_frame(master)
    # Tab accepts the default environment. Picking the last field must not
    # submit the form, even when all the other fields are valid.
    send(master, b"n\tEjemplo\r20000000001\r8\r", b"5 / 5")
    send(master, b"\r", b"Elegir")
    os.write(master, b"\x1b[B\r")
    assert b"Crear perfil" not in read_frame(master)
    send(master, b"\x1b[15~", b"Crear perfil")


def demo(master, cwd):
    frame = read_frame(master)
    assert b"Taller Demo" in frame and b"38;" not in frame and b"48;" not in frame
    enter, f2, f3, f5 = b"\r", b"\x1bOQ", b"\x1bOR", b"\x1b[15~"
    for key in [b"f", f2, enter, f5, f3, enter, f5, enter]:
        os.write(master, key)
        frame = read_frame(master)
    assert b"$ 100,00" in frame and b"borrador" in frame
    # A repeated Enter may open the menu but cannot confirm a sale.
    send(master, enter, b"Acciones")
    send(master, enter, b"S para confirmar")
    # Both shortcuts return to the same review, without saving the sale.
    for shortcut, filename in [(b"j", "review.json"), (b"p", "preview.pdf")]:
        os.write(master, shortcut)
        read_frame(master)
        if shortcut == b"p":
            options = send(master, enter, b"Enter Elegir")
            assert b"58 mm" in options and b"80 mm" in options
            assert b"58 mm" in send(master, b"58\r", b"2 / 2")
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
    assert b"PDF" in send(master, enter, b"Acciones")
    send(master, b"p", b"Guardar PDF")
    send(master, b"\x1b", b"0001-00000001")
    send(master, b"\x1b", b"Todas las acciones")


def invoice_with_pdf(master):
    assert b"Taller Demo" in read_frame(master)
    f2, f3, f5 = b"\x1bOQ", b"\x1bOR", b"\x1b[15~"
    send(master, b"f" + f2 + b"\r" + f5 + f3 + b"\r" + f5 + b"\r", b"borrador")
    send(master, b"g", b"Simular y guardar PDF")
    send(master, b"\r", b"Enter Elegir")
    send(master, b"\rventa.pdf" + f5, b"PDF guardado")


def linear(master, keys, expected):
    # One line per prompt. Waiting for the prompt also catches accidental
    # dependencies on cursor controls or special keys in the linear reader.
    assert b"Modo lineal" in read_frame(master, until=b"\n> ")
    screens = []
    for key in keys:
        os.write(master, (key + "\n").encode())
        screens.append(read_frame(master, until=b"\n> "))
    for marker in expected:
        assert any(marker.encode() in frame for frame in screens), f"Missing {marker}"


def check_private_pdf(path):
    assert path.read_bytes().startswith(b"%PDF-")
    assert path.stat().st_mode & 0o077 == 0


def agenda(master):
    assert b"Taller Demo" in read_frame(master)

    def paste(value):
        return b"\x1b[200~" + value + b"\x1b[201~"

    right, f2, f3, f5 = b"\x1b[C", b"\x1bOQ", b"\x1bOR", b"\x1b[15~"
    send(master, b"an" + paste(b"AAA Demo") + b"\r\r", b"Enter Elegir")
    # Cancel a tentative change. Two right arrows must still start at DNI.
    send(master, b"\x1b[B\x1b", b"DNI")
    send(master, right * 2, b"CUIL")
    send(master, b"\t" + paste(b"20000000001") + b"\r\t\r\r\r" + paste(b"A 30 dias")
         + b"\r" + paste(b"Muestra TUI") + f5, b"A 30 dias")
    send(master, b"s\x1b", b"Todas las acciones")
    send(master, b"ae", b"CUIL")
    send(master, b"\r", b"Enter Elegir")
    send(master, b"\x1b[B\r" + f5, b"CDI")
    send(master, b"s\x1b", b"Todas las acciones")
    frame = send(master, b"f" + f2 + b"\r", b"A 30 dias")
    assert b"Muestra TUI" in frame and b"CDI" in frame
    send(master, f5 + f3 + b"\r" + f5 + b"\r", b"borrador")
    send(master, b"s", b"0001-00000001")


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
    send(master, b"\x1b", b"Todas las acciones")
    os.write(master, b"f")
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
    prompt = read_frame(master, until=b"Esc para cancelar.")
    assert "Contraseña oculta".encode() in prompt
    marker = b"ui-no-echo-" + os.urandom(12).hex().encode()
    os.write(master, marker)
    assert not select.select([master], [], [], 0.2)[0], "Hidden input wrote to the terminal"
    os.write(master, b"\r")
    frame = read_frame(master, until=b"No se pudo validar el certificado")
    assert marker not in frame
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
                plain = env.get("ARCA_CONSOLE") == "plain"
                os.write(master, b":salir\n" if plain else b"\x03")
                assert child.wait(timeout=10) == 0
                if not plain:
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

    color = {**env, "COLORTERM": "truecolor"}
    color.pop("NO_COLOR")
    # Time-dependent effects use a deterministic clock in the Rust unit tests.
    color["ARCA_MOTION"] = "off"
    interactive(binary, color, cwd, welcome)
    assert run("summary")["profile"] is None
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

    # The contact workflow has its own sandbox. Never reuse a production profile.
    env["ARCA_HOME"] = str(cwd / "agenda")
    assert run("init", "--demo")["environment"] == "sandbox"
    interactive(binary, env, cwd, agenda)
    saved = run("invoice", "list")["rows"][0]
    assert saved["state"] == "simulated"
    invoice = run("invoice", "get", saved["id"])["invoice"]
    assert invoice["document_type"] == 87
    assert invoice["print"]["payment_terms"] == "A 30 dias"
    assert invoice["print"]["note"] == "Muestra TUI"

    # Test the combined action and batch reader on a separate local series.
    env["ARCA_HOME"] = str(cwd / "combined")
    assert run("init", "--demo")["environment"] == "sandbox"
    interactive(binary, env, cwd, invoice_with_pdf)
    check_private_pdf(cwd / "venta.pdf")
    first = run("invoice", "get", "0001-00000001")
    assert first["state"] == "simulated"
    batch = [dict(first["invoice"], number=n) for n in (2, 3, 4)]
    (cwd / "lote.json").write_text(json.dumps(batch), encoding="utf-8")
    env["ARCA_CONSOLE"] = "plain"
    interactive(binary, env, cwd, lambda fd: linear(
        fd,
        ["o", "lote.json", "s", ":abajo", "", "p", "80", "otra.pdf", "s"],
        ["Revisá el lote", "Lote simulado", "PDF guardado"],
    ))
    check_private_pdf(cwd / "otra.pdf")
    assert len(run("invoice", "list")["rows"]) == 4
    interactive(binary, env, cwd, lambda fd: linear(
        fd,
        ["t", "e", "", "Exterior Ficticio", "ABC12345", "212", "Simulada", "1",
         "7", "DOL", "1000", "Transferencia", "", "Servicio", "", "200", "", "g",
         "", "factura-e.pdf"],
        ["Factura E", "PDF guardado"],
    ))
    check_private_pdf(cwd / "factura-e.pdf")
    result = run("invoice", "get", "019-0001-00000001")
    assert result["state"] == "simulated" and result["invoice"]["export"]["id"] == 1
    assert len(run("invoice", "list")["rows"]) == 5

    # Keep the first terminal on an open list while a second process changes
    # the active issuer. Both profiles deliberately share the same invoice ID.
    env["ARCA_HOME"] = str(cwd / "switch")
    run("init", "--demo")
    for name in ("Primer cliente", "Segundo cliente"):
        if name == "Segundo cliente":
            run("init", "--profile", "Otro", "--issuer", "20000000001",
                "--point", "1", "--class", "C", "--env", "sandbox")
        payload = dict(first["invoice"], customer_name=name)
        (cwd / "local.json").write_text(json.dumps(payload), encoding="utf-8")
        assert run("invoice", "create", "local.json", "--confirm")["id"] == first["id"]
    run("profiles", "use", "Taller Demo")

    def switch_profile(fd):
        linear(fd, ["c"], ["Primer cliente"])
        run("profiles", "use", "Otro")
        os.write(fd, b"\n")
        detail = read_frame(fd, until=b"\n> ")
        assert b"Primer cliente" in detail and b"Segundo cliente" not in detail

    interactive(binary, env, cwd, switch_profile)
    assert run("summary")["profile"] == "Otro"

    # A class B receipt is also available on a class A profile. The profile
    # itself and the next number of its original series stay unchanged.
    run("init", "--profile", "Comercio AB", "--issuer", str(synthetic["issuer"]),
        "--point", "2", "--class", "A", "--env", "sandbox")
    interactive(binary, env, cwd, lambda fd: linear(
        fd,
        ["f", "B", "1", "", "Cliente ficticio", "96", "12345678", ":revisar",
         "Servicio", "", "100", "21", "", "s"],
        ["Clase del comprobante", "Recibo B", "Simulado"],
    ))
    saved = run("summary")
    assert saved["class"] == "A" and saved["rows"][0]["voucher_type"] == 9
    assert saved["next_numbers"]["1"] == 1 and saved["next_numbers"]["9"] == 2


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without Python optimization")
    with tempfile.TemporaryDirectory() as directory:
        check(Path(sys.argv[1]).resolve(strict=True), Path(directory).resolve())
    print("Confirmed interactive invoicing, profile isolation, terminal cleanup and cross-process events")
