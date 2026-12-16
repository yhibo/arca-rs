"""Check the rendered Pages artifact against the SDK's public service matrix."""

import json
import re
import sys
from html import unescape
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlsplit
from xml.etree import ElementTree


REGISTRY = re.compile(r"https://crates\.io/crates/([\w-]+)")

CLI_COMMANDS = [
    "cargo install arca-rs-cli --locked",
    "arca guide",
    "arca ui",
    "arca init --profile Negocio --issuer-file emisor.txt --point PUNTO --class C --env production",
    "arca --profile Negocio health --all",
    "arca health --all",
    "arca init --profile Pruebas --issuer-file emisor.txt --point PRUEBA --class C --env homologation",
    "leer-secreto | arca --profile Pruebas login --cert test.pem --key test.key --encrypted --service wsfev1",
    "leer-secreto | arca --profile Pruebas readiness",
    "arca --profile Pruebas promote --profile Negocio --point PUNTO",
    "leer-secreto | arca --profile Negocio login --cert cert.pem --key clave.pem --encrypted --service wsfev1",
    "leer-secreto | arca --profile Negocio readiness",
    "arca --profile Negocio invoice create factura.json",
    "arca --profile Negocio invoice create factura.json --preview-pdf vista.pdf",
    "arca profiles print show",
    "arca contacts search Sur",
    "arca contacts history Sur",
    "arca invoice create factura.json --save-draft venta.json",
    "arca invoice example E-goods",
    "arca invoice batch lote.json",
    "arca monotributo categories",
    "arca data backups",
    "leer-secreto | arca --profile Pruebas points list",
    "leer-secreto | arca --profile Pruebas activities list",
    "arca invoice recent 11 5",
    "arca invoice recent 11 5 --offline",
    "arca tables currencies",
    "arca fce threshold CUIT AAAAMMDD",
    "arca verify --manual datos.json",
    "arca taxpayer lookup self",
    "arca --profile Negocio invoice get ID",
    "leer-secreto | arca --profile Negocio invoice reconcile ID",
    "arca --profile Negocio invoice pdf ID --output copia.pdf",
    "arca init --demo",
    "arca invoice example C > factura.json",
    "arca invoice create factura.json",
    "arca invoice create factura.json --confirm",
    "arca invoice list",
    "arca invoice pdf 0001-00000001 --output prueba.pdf",
    "arca profiles list",
    "arca logs --follow",
    "arca sandbox start",
    "arca health",
    "arca mcp serve",
    "arca desktop create Arca",
    "arca services",
]


def check(actual, expected, field):
    if actual != expected:
        raise SystemExit(f"{field} expected {expected!r}, got {actual!r}")


def check_release_copy(text, path):
    text = unescape(text)
    copy = " ".join((text + " " + re.sub(r"<[^>]+>", " ", text)).split())
    marker = re.search(
        r"\b(?:en desarrollo|in development|development (?:build|version|features?)|"
        r"unreleased|coming soon|próximamente)\b|cargo build --release --locked -p arca-rs-cli|"
        r"target/release/arca\b", copy, re.IGNORECASE,
    )
    if marker:
        raise SystemExit(f"{path} references an unreleased feature: {marker.group()}")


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
        self.crates = set()
        self.in_catalog = False
        self.in_cli = path.parent.name == "cli"
        self.ids = set()
        self.references = set()
        self.local_links = []
        self.meta = {}
        self.schema = []
        self.in_schema = False
        self.videos = []
        self.cli_steps = []
        self.cli_targets = []
        self.cli_routes = []
        self.cli_commands = []
        self.command_parent = False
        self.in_command = False
        self.frames = []
        self.drafts = []
        self.samples = []
        self.cli_text = []
        self.row = None
        html = path.read_text()
        check_release_copy(html, path)
        check("__BASE_URL__" in html, False, f"{path} unresolved base URL")
        self.feed(html)
        self.close()
        check(self.references - self.ids, set(), f"{path} unresolved ARIA labels and controls")
        self.schema = json.loads("".join(self.schema))
        if not self.in_cli:
            check(sorted(self.remaining), [], f"{path} missing services")
            check("cli" in self.ids, True, f"{path} legacy #cli link")
            return
        check(self.videos, ["walkthrough.mp4", "automation.mp4"], f"{path} demo sources")
        steps = [f"cli-step-{number}" for number in range(1, 5)]
        check(self.cli_steps, steps, f"{path} static CLI steps")
        check(self.cli_targets, steps, f"{path} CLI controls")
        check(self.cli_routes, ["cli-direct", "cli-tutorial"], f"{path} CLI routes")
        check(self.cli_commands, CLI_COMMANDS, f"{path} CLI command sequence")
        check(self.frames, ["tour", "dashboard", "palette", "invoice", "review"], f"{path} CLI tour")
        check(self.drafts, ["borrador.pdf"], f"{path} CLI draft")
        check(self.samples, ["sample-a4.pdf", "sample-80.pdf", "sample-58.pdf"], f"{path} CLI samples")
        cli = "".join(self.cli_text)
        for term in ("arca-rs-cli", "TUI", "rustls", "RustCrypto", "TLS", "WSAA", "openssl", "aws-lc-rs", "100.00 PES", "602", "no_results"):
            check(term in cli, True, f"{path} CLI context {term}")
        notice = "Local simulation" if "en" in path.parts else "Simulación local"
        for term in (notice, "arca invoice types", 'export ARCA_HOME="$PWD/state"',
                     "arca invoice example C > venta.json", "--issue sandbox --pdf venta.pdf",
                     "--issue production --pdf definitiva.pdf", "--passphrase-line", "pdf_recovery",
                     "invoice batch lote.json --issue sandbox", "invoice reconcile ID"):
            check(term in cli, True, f"{path} CLI example {term}")
        for flag in ("--submit", "--approve"):
            check(flag in cli, False, f"{path} CLI submission flag {flag}")

    def handle_starttag(self, tag, attrs):
        attr = dict(attrs)
        if tag == "a" and (package := REGISTRY.match(attr.get("href", ""))):
            self.crates.add(package[1])
        if "id" in attr:
            check(attr["id"] in self.ids, False, f"{self.path} duplicate ID {attr['id']}")
            self.ids.add(attr["id"])
        for name in ("aria-controls", "aria-labelledby", "aria-describedby", "for"):
            self.references.update(attr.get(name, "").split())
        for name in ("href", "src", "poster"):
            if name not in attr:
                continue
            link = urlsplit(attr[name])
            if not link.scheme and not link.netloc:
                self.local_links.append(link)
        if tag == "meta":
            self.meta[attr.get("name") or attr.get("property")] = attr.get("content")
        if tag == "script" and attr.get("type") == "application/ld+json":
            self.in_schema = True
        if tag == "img":
            check(all(name in attr for name in ("alt", "width", "height")), True, f"{self.path} image")
        if tag == "video":
            check("controls" in attr and "autoplay" not in attr and attr.get("preload") == "none"
                  and "aria-describedby" in attr, True, f"{self.path} video playback")
        if tag == "source" and attr.get("type") == "video/mp4":
            source = self.path.parent / attr["src"]
            self.videos.append(source.name)
            check(0 < source.stat().st_size <= 3_000_000, True, f"{source} video budget")
        if self.in_cli:
            if tag == "a" and "data-frame" in attr:
                frame = attr["data-frame"]
                self.frames.append(frame)
                media = self.path.parent / attr["href"]
                name = "walkthrough.mp4" if frame == "tour" else f"{frame}.png"
                check(media.name, name, f"{self.path} tour link")
                check(0 < media.stat().st_size <= 3_000_000, True, f"{name} media budget")
            if tag == "a" and attr.get("class") == "cli-draft":
                draft = self.path.parent / attr["href"]
                self.drafts.append(draft.name)
                data = draft.read_bytes()
                check(data.startswith(b"%PDF-") and b"BORRADOR" in data and b"SIN VALIDEZ FISCAL" in data
                      and b"/QR Do" not in data and b"CAE" not in data,
                      True, f"{draft} local draft")
            if tag == "a" and "assets/examples/" in attr.get("href", ""):
                sample = self.path.parent / attr["href"]
                self.samples.append(sample.name)
                data = sample.read_bytes()
                check(data.startswith(b"%PDF-") and b"EJEMPLO" in data and b"SIN VALIDEZ FISCAL" in data
                      and data.count(b"/QR Do") == 1 and b"BORRADOR" not in data,
                      True, f"{sample} QR sample")
            if attr.get("class") == "cli-step":
                check("hidden" in attr, False, f"{self.path} CLI fallback")
                self.cli_steps.append(attr["id"])
            if attr.get("id") in ("cli-direct", "cli-tutorial"):
                check("hidden" in attr, False, f"{self.path} CLI route fallback")
                self.cli_routes.append(attr["id"])
            if tag == "button" and attr.get("id", "").startswith("cli-tab-"):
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
        if self.in_schema:
            self.schema.append(data)
        if self.in_cli:
            self.cli_text.append(data)
            if self.in_command:
                self.cli_commands[-1] += data
        if self.row and data.strip():
            self.row[-1] += data.strip()

    def handle_endtag(self, tag):
        if tag == "script":
            self.in_schema = False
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
    pages = {}
    locations = set()
    services = service_matrix()
    root = Path(__file__).resolve().parents[2]
    crates = {"arca-rs", "arca-rs-cli"} | {p.parent.name for p in root.glob("crates/*/Cargo.toml")}
    index = (site / "llms.txt").read_text()
    check_release_copy(index, site / "llms.txt")
    check(set(REGISTRY.findall(index)), crates, "llms.txt packages")
    check(CLI_COMMANDS[0] in index, True, "llms.txt CLI installation")
    for subdir in ("", "cli/"):
        urls = {"es": f"{base}/{subdir}", "en": f"{base}/en/{subdir}"}
        locations.update(urls.values())
        alternates = [("alternate", lang, url) for lang, url in urls.items()]
        alternates.append(("alternate", "x-default", urls["es"]))
        for lang, prefix, core in (("es", "", "Base"), ("en", "en/", "Core")):
            path = site / prefix / subdir / "index.html"
            page = Guide(path, core, services)
            pages[path.resolve()] = page
            check(page.crates, {"arca-rs-cli"} if subdir else crates, f"{path} crates.io links")
            expected = [("canonical", "", urls[lang]), *alternates]
            check(sorted(page.links), sorted(expected), f"{path} canonical and hreflang")
            check(page.meta["og:url"], urls[lang], f"{path} social URL")
            check(page.schema["url"], urls[lang], f"{path} structured URL")
            check(page.schema["name"], "arca-rs-cli" if subdir else "arca-rs", f"{path} package")
            check(page.schema["description"], page.meta["description"], f"{path} description")
            check(f"({urls[lang]})" in index, True, f"llms.txt link to {path}")

    for path, page in pages.items():
        for link in page.local_links:
            target = (path.parent / link.path).resolve() if link.path else path
            if target.is_dir():
                target /= "index.html"
            check(target.is_relative_to(site.resolve()) and target.is_file(), True, f"{path} {link.path}")
            if link.fragment and target in pages:
                anchor = link.fragment.split("/", 1)[0]
                check(anchor in pages[target].ids, True, f"{target} #{anchor}")

    sitemap = ElementTree.parse(site / "sitemap.xml")
    ns = {"": "http://www.sitemaps.org/schemas/sitemap/0.9"}
    published = [node.text for node in sitemap.findall("url/loc", ns)]
    check(sorted(published), sorted(locations), "sitemap.xml")
    lines = (site / "robots.txt").read_text().splitlines()
    directives = [line.strip() for line in lines if line.strip() and not line.startswith("#")]
    check(directives, ["User-agent: *", "Allow: /", "Sitemap: " + base + "/sitemap.xml"], "robots.txt")
    print(f"Verified {len(services)} services, SDK and CLI pages in both languages and links for {base}")


if __name__ == "__main__":
    main(sys.argv[1])
