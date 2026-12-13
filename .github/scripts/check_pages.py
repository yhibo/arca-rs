"""Check the rendered Pages artifact against the SDK's public service matrix."""

import sys
from html.parser import HTMLParser
from pathlib import Path
from xml.etree import ElementTree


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
        self.row = None
        self.feed(path.read_text())
        self.close()
        check(sorted(self.remaining), [], f"{path} missing services")

    def handle_starttag(self, tag, attrs):
        attr = dict(attrs)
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
        if self.row and data.strip():
            self.row[-1] += data.strip()

    def handle_endtag(self, tag):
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
