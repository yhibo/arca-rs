"""Build public search data solely from the reviewed coverage table."""

import json
from collections import Counter
from pathlib import Path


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
