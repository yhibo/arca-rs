"""Build public search data from the coverage table and the offline CLI."""

import json
from collections import Counter
from pathlib import Path


def unique_map(items):
    result = dict(items)
    if len(items) != len(result):
        raise ValueError("Duplicate recovery key")
    return result


def add_recovery(grouped):
    routes = json.loads(
        Path("tools/arca-rs-cli/recovery.json").read_text(), object_pairs_hook=unique_map
    )
    if set(routes) - set(grouped):
        raise ValueError("Unexpected service in recovery catalog")
    for service, entries in grouped.items():
        reads = {op for op, kind, _ in entries if kind == "read"}
        writes = {op for op, kind, _ in entries if kind == "write"}
        plan = routes.get(service, {})
        if set(plan) != writes:
            raise ValueError(f"Recovery coverage mismatch in {service}")
        for entry in entries:
            op = entry[0]
            if op not in writes:
                continue
            options = plan[op]
            if (not isinstance(options, list) or len(options) != len(set(options))
                    or not set(options) <= reads):
                raise ValueError(f"Invalid candidate in {service}.{op}")
            entry.append(options)


def build():
    grouped = {}
    names = set()
    status = Counter()
    kinds = Counter()
    for row in Path("docs/coverage.md").read_text().splitlines():
        if not row.startswith("| ") or row.startswith("| Service |"):
            continue
        service, operation, support, proof, live, _, _ = map(str.strip, row.split("|")[1:-1])
        if support == "No":
            continue
        kind = proof.split(" · ")[-1]
        if support != "Typed" or kind not in {"login", "read", "write"}:
            raise ValueError(f"Unknown operation class in {service}.{operation}")
        if (service, operation) in names:
            raise ValueError(f"Duplicate {service}.{operation}")
        names.add((service, operation))
        status[live] += 1
        kinds[kind] += 1
        if kind == "write" and live != "No":
            raise ValueError("Review evidence and guide before recording any live write")
        grouped.setdefault(service, []).append([operation, kind, live])
    if kinds != {"read": 570, "write": 234, "login": 1}:
        raise ValueError("Review operation effects and update the bilingual guide")
    if (len(grouped), len(names), status["Pass"]) != (65, 805, 233):
        raise ValueError("Update the guide and its release snapshot together")
    add_recovery(grouped)
    # Exclude source links, fixtures and account-specific data from the browser index.
    for section in ("site/index.html", "site/en/index.html"):
        html = Path(section).read_text()
        for name in grouped:
            if f"<code>{name}</code>" not in html:
                raise ValueError(f"Unknown service in {section}: {name}")
    Path("site/assets/operations.json").write_text(
        json.dumps(grouped, separators=(",", ":"), ensure_ascii=False) + "\n"
    )


if __name__ == "__main__":
    build()
