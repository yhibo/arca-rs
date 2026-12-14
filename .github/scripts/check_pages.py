"""Check the rendered Pages artifact against the SDK's public service matrix."""

import sys
from html.parser import HTMLParser
from pathlib import Path
from xml.etree import ElementTree


CLI_COMMANDS = [
    "cargo install --locked --path tools/arca-rs-cli",
    "arca init --demo",
    "arca",
    "arca invoice example C > factura.json",
    "arca invoice create factura.json",
    "arca invoice create factura.json --confirm",
    "arca invoice list",
    "arca invoice pdf 0001-00000001 --output prueba.pdf",
    "arca logs --follow",
    "arca sandbox start",
    "arca health",
    "arca health --all",
    "arca taxpayer lookup self",
    "arca mcp serve",
    "arca desktop create Arca",
    "arca services",
]


def check(actual, expected, field):
    if actual != expected:
        raise SystemExit(f"{field} expected {expected!r}, got {actual!r}")


def service_matrix():
    services = {}
    for line in Path("docs/services.md").read_text().splitlines():
        if line.startswith("## "):
            feature = line[3:].strip()
        elif line.startswith("| ["):
            link, _, local, _, _, public, authorized, *_ = map(str.strip, line.split("|")[1:])
            name = link[1:].split("]")[0]
            check(name in services, False, f"Duplicate service {name}")
            services[name] = feature, int(local.split("/")[0]), int(public) + int(authorized)
    return services


class Guide(HTMLParser):
    def __init__(self, path, core_label, services):
        super().__init__()
        self.path = path
        self.core_label = core_label
        self.remaining = services.copy()
        self.links = []
        self.in_catalog = False
        self.in_cli = False
        self.cli_steps = []
        self.cli_targets = []
        self.cli_commands = []
        self.command_parent = False
        self.in_command = False
        self.cli_text = []
        self.row = None
        self.feed(path.read_text())
        self.close()
        check(sorted(self.remaining), [], f"{path} missing services")
        steps = [f"cli-step-{number}" for number in range(1, 5)]
        check(self.cli_steps, steps, f"{path} static CLI steps")
        check(self.cli_targets, steps, f"{path} CLI controls")
        check(self.cli_commands, CLI_COMMANDS, f"{path} CLI command sequence")
        for term in ("Rust", "TLS", "WSAA", "openssl", "aws-lc-rs", "0.1.0", "100.00 PES"):
            check(term in "".join(self.cli_text), True, f"{path} CLI context {term}")

    def handle_starttag(self, tag, attrs):
        attr = dict(attrs)
        if tag == "section":
            self.in_cli = attr.get("id") == "cli"
        if self.in_cli:
            if attr.get("class") == "cli-step":
                check("hidden" in attr, False, f"{self.path} CLI fallback")
                self.cli_steps.append(attr["id"])
            if tag == "button" and "aria-controls" in attr:
                self.cli_targets.append(attr["aria-controls"])
            if attr.get("class") == "cli-command" or tag == "dt":
                self.command_parent = True
            if self.command_parent and tag == "code":
                self.command_parent = False
                self.in_command = True
                self.cli_commands.append("")
        if tag == "link" and attr.get("rel") in ("canonical", "alternate"):
            self.links.append((attr["rel"], attr.get("hreflang", ""), attr["href"]))
        if tag == "table":
            self.in_catalog = attr.get("id") == "catalog"
        if self.in_catalog and tag == "tr" and "data-feature" in attr:
            self.feature = attr["data-feature"]
            self.row = []
        if self.row is not None and tag in ("td", "code"):
            if tag == "td" and not self.row:
                self.group = attr["data-group"]
            self.row.append("")

    def handle_data(self, data):
        if self.in_cli:
            self.cli_text.append(data)
            if self.in_command:
                self.cli_commands[-1] += data
        if self.row and data.strip():
            self.row[-1] += data.strip()

    def handle_endtag(self, tag):
        if tag == "section":
            self.in_cli = False
        if tag == "code":
            self.in_command = False
        if tag == "table":
            self.in_catalog = False
        if tag == "tr" and self.row is not None:
            _, name, label, local, live = self.row
            field = f"{self.path} {name}"
            check((self.feature, int(local), int(live)), self.remaining.pop(name, None), field)
            expected = self.core_label if self.feature == "core" else self.feature
            check((self.group, label), (expected, expected), f"{field} feature labels")
            self.row = None


def main(base):
    site = Path("site")
    urls = {"es": base + "/", "en": base + "/en/"}
    alternates = [("alternate", lang, url) for lang, url in urls.items()]
    alternates.append(("alternate", "x-default", urls["es"]))
    services = service_matrix()
    for lang, filename, core in (("es", "index.html", "Base"), ("en", "en/index.html", "Core")):
        page = Guide(site / filename, core, services)
        expected = [("canonical", "", urls[lang]), *alternates]
        check(sorted(page.links), sorted(expected), f"{filename} canonical and hreflang")

    sitemap = ElementTree.parse(site / "sitemap.xml")
    ns = {"": "http://www.sitemaps.org/schemas/sitemap/0.9"}
    locations = [node.text for node in sitemap.findall("url/loc", ns)]
    check(sorted(locations), sorted(urls.values()), "sitemap.xml")
    lines = (site / "robots.txt").read_text().splitlines()
    directives = [line.strip() for line in lines if line.strip() and not line.startswith("#")]
    check(directives, ["User-agent: *", "Allow: /", "Sitemap: " + base + "/sitemap.xml"], "robots.txt")
    print(f"Verified {len(services)} services in both languages and links for {base}")


if __name__ == "__main__":
    main(sys.argv[1])
