"""Verify downstream feature unification and portable document dependencies."""

import subprocess


def graph(*packages, edges="normal"):
    args = [arg for name in packages for arg in ("-p", name)]
    return subprocess.check_output(
        [
            "cargo", "tree", "--color", "never", "--frozen", "--edges", edges, "--prefix", "none",
            "--format", "{p} |{f}", *args,
        ],
        text=True,
    ).splitlines()


def sdk_features(*packages):
    rows = {line.split("|")[1].removesuffix(" (*)") for line in graph(*packages)
            if line.startswith("arca-rs v")}
    if len(rows) != 1:
        raise SystemExit(f"Unexpected SDK graph in {packages} ({rows})")
    return rows.pop()


for name in ["arca-rs-postgres", "arca-rs-sqlx", "arca-rs-invoicing"]:
    if sdk_features(name):
        raise SystemExit(f"{name} activated extra SDK features")
if sdk_features("arca-rs-cli") != "invoicing,production,registry":
    raise SystemExit("CLI should support explicit production for invoice and registry services")
for package in ("arca-rs", "arca-rs-cli"):
    names = {row.split()[0] for row in graph(package, edges="normal,build")}
    native = {"cc", "cmake", "openssl", "openssl-sys", "native-tls", "aws-lc-rs", "aws-lc-sys", "ring"}
    if banned := names.intersection(native):
        raise SystemExit(f"Native dependency in {package} defaults: {banned}")
if sdk_features("arca-rs-checks") != "invoicing":
    raise SystemExit("Voucher checks should enable only invoicing")
if sdk_features("arca-rs-postgres", "arca-rs-registry") != "registry":
    raise SystemExit("Registry combination unexpectedly activates other services")
for name, banned in {
    "arca-rs-sqlx": {"deadpool-postgres", "tokio-postgres", "sqlx-sqlite", "sqlx-mysql", "sqlx-macros"},
    "arca-rs-postgres": {"sqlx", "sqlx-core"},
    "arca-rs-workflows": {"arca-rs", "tokio", "sqlx", "reqwest"},
    "arca-rs": {"sqlx", "sqlx-core", "deadpool-postgres", "tokio-postgres"},
}.items():
    if unexpected := banned.intersection(line.split()[0] for line in graph(name)):
        raise SystemExit(f"Unexpected drivers in {name} ({unexpected})")
for name in ["arca-rs-documents", "arca-rs-pdf"]:
    names = {line.split()[0] for line in graph(name)}
    if forbidden := names.intersection({"arca-rs", "openssl", "openssl-sys", "reqwest", "tokio"}):
        raise SystemExit(f"Non-portable dependencies in {name} ({forbidden})")
print("Document crates are isolated and SDK adapters preserve feature selection")
