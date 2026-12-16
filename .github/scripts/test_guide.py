"""Exercise the rendered guide with a local Chromium browser and no JS dependencies."""

import os
import shutil
import subprocess
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Thread


PROBE = """
<!doctype html>
<meta charset="utf-8">
<link rel="icon" href="data:,">
<body>
<iframe width="320" height="700" src="LANG#ENTRY"></iframe>
<script>
const frame = document.querySelector("iframe");
const check = (ok, message) => { if (!ok) throw Error(message); };
const tick = () => new Promise((resolve) => setTimeout(resolve, 50));
const widths = [320, 390, 768, 960, 1024, 1280, 1440];
const doc = () => frame.contentDocument;
const find = selector => doc().querySelector(selector);
async function viewport(width, href) {
  frame.width = width;
  await tick();
  check(find('header a[href="' + href + '"]').offsetHeight, "Product navigation " + width);
  const ridge = find(".horizon").getBoundingClientRect();
  const peak = ridge.top + ridge.height * .22;
  const links = find(".requirements, .quick-links").getBoundingClientRect();
  check(peak > links.bottom && peak + frame.contentWindow.scrollY < frame.height, "Andes in view " + width);
  const menu = find(".nav-toggle");
  if (width <= 920) {
    check(menu.offsetHeight && !find("#sections").offsetHeight, "mobile sections " + width);
    menu.click();
    check(menu.getAttribute("aria-expanded") === "true" && find("#sections a").offsetHeight, "menu open");
    doc().dispatchEvent(new KeyboardEvent("keydown", {key: "Escape"}));
    check(!find("#sections").offsetHeight && doc().activeElement === menu, "menu focus");
  } else {
    check(!menu.offsetHeight && find("#sections").offsetHeight, "wide sections " + width);
  }
  check(doc().documentElement.scrollWidth === doc().documentElement.clientWidth, "overflow " + href + width);
}

async function sdk(doc, version) {
    if (frame.contentWindow.location.hash === "#cli") {
      frame.contentWindow.location.hash = "#operations/wsfev1/FECAESolicitar";
    }
    for (let i = 0; i < 80 && !find(".recovery a"); i++) await tick();
    check(find(".recovery a")?.innerText === "FECompConsultar", "lost response");
    check(find("#op-results details").open, "deep link");
    check(find("a.language").hash === frame.contentWindow.location.hash, "language");
    find(".recovery a").click();
    await tick();
    check(!find(".recovery") && find("#op-results summary").innerText.includes("FECompConsultar"), "follow");
    find("#op-clear").click();
    check(find("#op-count").innerText.endsWith(" 805"), "reset");
    for (const [kind, total] of [["write",234],["read",570],["login",1]]) {
      const select = find("#op-kind");
      select.value = kind;
      select.dispatchEvent(new Event("input"));
      check(find("#op-count").innerText.endsWith(" " + total), kind);
    }
    const boxes = [...doc.querySelectorAll("#modules input")];
    const groups = [...doc.querySelectorAll("#catalog tbody tr")];
    check(find("#manifest").textContent.includes('arca-rs = "' + version + '"'), "SDK dependency");
    check(find("#cli .primary").getAttribute("href") === "cli/", "CLI guide link");
    check(boxes.length === 6, "module count");
    const expanded = find(".expand");
    expanded.click();
    check(expanded.getAttribute("aria-expanded") === "true" && groups.every(row => !row.hidden), "full catalog");
    expanded.click();
    check(expanded.getAttribute("aria-expanded") === "false" && groups.filter(row => !row.hidden).length === 8, "short catalog");
    for (let mask = 0; mask < 64; mask++) {
      boxes.forEach((b, i) => b.checked = Boolean(mask & (1 << i)));
      boxes[0].dispatchEvent(new Event("change", {bubbles: true}));
      const choices = boxes.filter(b => b.checked).map(b => b.value);
      const rows = groups.filter(r => r.dataset.feature === "core" || choices.includes(r.dataset.feature));
      const total = rows.reduce((n, r) => n + Number(r.cells[2].innerText), 0);
      const snippet = find("#recipe-code").textContent;
      check(snippet.includes('version = "' + version + '"'), "recipe version");
      for (const b of boxes) check(snippet.includes('"' + b.value + '"') === b.checked, "snippet");
      check(snippet.includes("default-features = false"), "default features");
      check(find("#recipe-count").textContent.match(/[0-9]+/g).join() === [rows.length,total].join(), "counts");
    }
    const buttons = doc.querySelectorAll("#lab-options button");
    const examples = {
      "demo-loss": "arca preflight homologation wsfev1 FECAESolicitar",
      "demo-registry": "arca manifest wsfev1 ws_sr_padron_a13",
      "demo-pdf": "arca invoice sample --paper 80 --output sample.pdf",
      "demo-checks": "cargo test --locked -p arca-rs-cli --features checks --test commands voucher_preflight",
      "demo-sqlx": "cargo test --locked -p arca-rs-sqlx --lib"
    };
    check(buttons.length === Object.keys(examples).length, "examples");
    for (const button of buttons) {
      button.click();
      const demos = doc.querySelectorAll(".exercise:not([hidden])");
      check(demos.length === 1 && demos[0].id === button.getAttribute("aria-controls"), "example panel");
      check(demos[0].querySelector("code").textContent === examples[demos[0].id], demos[0].id + " command");
    }
    for (const width of widths) {
      await viewport(width, "cli/");
      if (width >= 1024) {
        for (const selector of ["#services > p", "#operations > p", "#workspace > p", "#setup p", "#op-panel .legend"]) {
          const paragraph = find(selector);
          check(paragraph.clientWidth === paragraph.parentElement.clientWidth, "Narrow text " + selector + " at " + width);
        }
      }
    }
}

async function cli(doc, version) {
    check(find("#cli-step-1 code").textContent === "cargo install arca-rs-cli --locked", "CLI install");
    check(find("#install-cli").textContent === find("#cli-step-1 code").textContent, "CLI hero install");
    check(find("a.language").hash === "#vouchers", "bilingual CLI anchor");
    const codes = [...doc.querySelectorAll("#types button")];
    check(codes.map(b => b.textContent).join() ===
      "1,2,3,4,6,7,8,9,11,12,13,15,19,20,21,201,202,203,206,207,208,211,212,213", "voucher catalog");
    for (const button of codes) {
      button.click();
      check(find("#type-code").textContent === button.textContent, "template code");
      check(find("#types button[aria-pressed=true]") === button, "selected type");
      check(!find("#" + button.closest("tr").dataset.family).hidden, "template context");
      check(find("#note").hidden === ![2,3].includes(button.closest("td").cellIndex), "original reference");
    }
    const search = find("#reference-search");
    for (const [term, count] of [["reconcile",1], ["zzzzz",0], ["",7]]) {
      search.value = term;
      search.dispatchEvent(new Event("input"));
      check(doc.querySelectorAll("#commands details:not([hidden])").length === count, "search " + term);
      if (term && count) check(find("#commands details:not([hidden])").open, "matching commands visible");
    }
    check(find("#tui-keys a").hash === "#setup", "demo points to released installation");
    const guide = find('#automation a[href*="/docs/direct"]');
    check(guide.href.includes("/blob/v" + version + "/tools/arca-rs-cli/"), "versioned integration guide");
    const movie = find("#frame-tour");
    for (const video of [movie, find("#automation video")]) {
      const container = video.closest(".movie");
      check(!video.autoplay && video.preload === "none", "no autoplay or preloading");
      const range = container.querySelector(".movie-seek");
      if (video.controls) continue; // Some test browsers cannot decode H.264.
      check(range?.max === container.dataset.duration && range.value === "0", "timeline");
      check(range.offsetHeight >= 24 && range.getBoundingClientRect().bottom <=
        container.querySelector(".movie-toggle").getBoundingClientRect().top + 1, "seek target and control spacing");
      check(container.querySelector(".movie-toggle").getAttribute("aria-label"), "video play button");
      check(container.querySelector(".movie-controls").offsetHeight === 56, "control bar height");
      const chapters = container.querySelector(".movie-list");
      const current = container.querySelector(".movie-chapter");
      check(chapters.children.length === (video === movie ? 7 : 5), "chapter count");
      check(current.textContent.trim() && chapters.querySelector('[aria-current="true"]'), "current chapter");
      current.click();
      check(!chapters.hidden && chapters.contains(doc.activeElement), "chapter picker");
      doc.activeElement.dispatchEvent(new KeyboardEvent("keydown", {key: "Escape", bubbles: true}));
      check(chapters.hidden && doc.activeElement === current, "chapter picker focus");
    }
    const equivalent = find("#equivalent");
    const command = equivalent.textContent.replaceAll(String.fromCharCode(92, 10), "").replace(/ +/g, " ");
    check(command === "arca --profile 'Taller Demo' fc --customer 'Cliente de prueba' --template Muestra --issue sandbox --pdf venta.pdf", "equivalent command");
    check(find("#demo-init").textContent === 'export ARCA_HOME="$PWD/state"' + String.fromCharCode(10) + 'arca init --demo', "isolated demo setup");
    for (const [chapter, line] of [0,1,1,1,2,2,2].entries()) {
      movie.parentElement.dispatchEvent(new CustomEvent("chapterchange", {detail: chapter}));
      check(equivalent.children[line].classList.contains("active"), "matching video chapter");
      check(equivalent.querySelectorAll(".active").length === 1, "one highlighted line");
    }
    movie.dispatchEvent(new Event("ended"));
    check(!equivalent.querySelector(".active"), "complete example after playback");
    find("#open-scenes").click();
    const modal = find(".scene-modal");
    check(modal.open && modal.contains(find("#tui-keys")), "keyboard guide");
    for (const name of ["dashboard", "palette", "invoice", "review"]) {
      const link = find('[data-frame="' + name + '"]');
      check(link.offsetHeight && link.href === link.querySelector("img").src, "full screenshot");
    }
    modal.close();
    const uiCommand = find(".cli-story p code:last-of-type");
    check(uiCommand.textContent === "arca ui" && find(".cli-story p").textContent.includes("TUI"), "Interactive command");
    check(doc.activeElement === find("#open-scenes"), "keyboard guide returns focus");
    const sheet = find(".invoice-sheet");
    for (const size of ["80", "58", "a4"]) {
      find('#paper input[value="' + size + '"]').click();
      const preview = find("#pdf img:not([hidden])");
      const pdf = find("#pdf a[data-paper]:not([hidden])");
      check(pdf.href.endsWith("sample-" + size + ".pdf"), "paper sample");
      check(sheet.href === preview.src && preview.src.endsWith("sample-" + size + ".webp"), "preview");
      check(find("#sample-command").textContent === "arca invoice sample --paper " + size
        + " --output " + size + ".pdf", "print command");
    }
    const steps = [...doc.querySelectorAll("#cli-steps [role=tab]")];
    check(steps.length === 4, "CLI selector");
    const selected = i => {
      const panels = doc.querySelectorAll(".cli-step:not([hidden])");
      check(panels.length === 1 && steps[i].getAttribute("aria-controls") === panels[0].id, "CLI panel");
      check(panels[0].getAttribute("aria-labelledby") === steps[i].id, "CLI label");
      check(steps.every((tab, j) => tab.tabIndex === (i === j ? 0 : -1)
        && tab.getAttribute("aria-selected") === String(i === j)), "CLI tab stops");
    };
    selected(0);
    steps[0].focus();
    for (const [key, index] of [["ArrowRight",1],["End",3],["ArrowDown",0],["ArrowLeft",3],["Home",0]]) {
      doc.activeElement.dispatchEvent(new KeyboardEvent("keydown", {key, bubbles:true}));
      selected(index);
      check(doc.activeElement === steps[index], "CLI keyboard focus");
    }
    find("#cli-next").click();
    selected(1);
    const routes = [...doc.querySelectorAll("#cli-route input")];
    check(routes.length === 2 && !find("#cli-route").hidden, "CLI routes");
    const routeSelected = i => {
      check(routes.every((r, j) => r.checked === (i === j)
        && find("#" + r.getAttribute("aria-controls")).hidden === (i !== j)), "CLI profile routes");
    };
    routeSelected(0);
    check(find("#cli-direct code").textContent.endsWith("--env production"), "production first");
    routes[1].click();
    routeSelected(1);
    check(find("#cli-tutorial").innerText.includes("Pruebas promote --profile Negocio"), "promotion");
    find("#cli-next").click();
    selected(2);
    check(find("#cli-step-3").innerText.includes("Negocio login"), "separate production login");
    find("#cli-back").click();
    routeSelected(1);
    routes[0].click();
    routeSelected(0);
    for (const button of doc.querySelectorAll(".cli-command button")) {
      const command = button.previousElementSibling.textContent;
      check(button.getAttribute("aria-label").endsWith(command), "CLI copy label");
      check(!/--(submit|approve|confirm|key|issue)|[>|]/.test(command), "CLI unsafe copy button");
    }
    find("#cli-back").click();
    selected(0);
    check(find("#cli-back").disabled, "CLI start");
    steps[3].click();
    find("#cli-next").click();
    selected(0);
    for (const details of doc.querySelectorAll("details")) details.open = true;
    for (const width of widths) {
      // Check the landing view first, then the fully expanded layout for overflow.
      find(".prepare").open = false;
      await viewport(width, "../");
      find(".prepare").open = true;
      check(codes.every(button => button.offsetHeight >= 44), "voucher targets " + width);
      const chapter = find(".cli-player .movie-chapter span");
      if (chapter) check(chapter.scrollWidth <= chapter.clientWidth, "chapter label " + width);
      check(uiCommand.getClientRects().length === 1, "Wrapped TUI command " + width);
      if (width >= 1024) {
        const left = element => element.getBoundingClientRect().left;
        check(Math.abs(left(movie) - left(find(".cli-window"))) < 2, "CLI columns " + width);
      }
      for (const [i, step] of steps.entries()) {
        step.click();
        selected(i);
        check(doc.documentElement.scrollWidth === doc.documentElement.clientWidth, "overflow " + width);
        if (i === 0) check(find("#cli-step-1 kbd").offsetHeight, "CLI shortcuts " + width);
        if (i === 1) {
          routes[1].click();
          check(find("#cli-tutorial kbd").offsetHeight, "CLI promotion shortcuts " + width);
          check(doc.documentElement.scrollWidth === doc.documentElement.clientWidth, "tutorial overflow " + width);
          routes[0].click();
        }
      }
    }
}

frame.onload = async () => {
  try {
    await doc().fonts.ready;
    const animate = frame.contentWindow.matchMedia("(prefers-reduced-motion: no-preference)").matches;
    const landscape = frame.contentWindow.getComputedStyle(find(".horizon")).backgroundImage;
    check(landscape.includes("andes.svg"), "Andes background");
    check(find(".sky-motion").hidden === !animate, "landscape motion preference");
    check(find("canvas.sky").width > 0, "night sky");
    const metadata = JSON.parse(find('script[type="application/ld+json"]').textContent);
    check(find(".release").textContent === "v" + metadata.version, "version badge");
    if (metadata.name === "arca-rs") await sdk(doc(), metadata.version);
    else await cli(doc(), metadata.version);
    document.body.textContent = "guide-ok";
  } catch (error) {
    document.body.textContent = String(error);
  }
};
</script>
"""


def main():
    browser = os.getenv("CHROME") or shutil.which("google-chrome") or shutil.which("chromium")
    if not browser:
        raise SystemExit("Set CHROME to a Chromium executable")
    with TemporaryDirectory() as temp:
        root = Path(temp)
        site = root / "site"
        shutil.copytree("site", site)
        handler = partial(SimpleHTTPRequestHandler, directory=site)
        with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
            Thread(target=server.serve_forever, daemon=True).start()
            try:
                for lang, entry in (
                    ("./", "cli"), ("en/", "operations/wsfev1/FECAESolicitar"),
                    ("cli/", "vouchers"), ("en/cli/", "vouchers"),
                ):
                    (site / "probe.html").write_text(PROBE.replace("LANG", lang).replace("#ENTRY", "#" + entry))
                    result = subprocess.run(
                        [
                            browser, "--headless", "--disable-background-networking",
                            "--no-first-run", "--disable-component-update", "--disable-gpu",
                            f"--user-data-dir={root / 'profile'}", "--virtual-time-budget=8000",
                            *(["--force-prefers-reduced-motion"] if lang.startswith("en/") else []),
                            "--dump-dom", f"http://127.0.0.1:{server.server_port}/probe.html?{lang}",
                        ],
                        capture_output=True, timeout=105, check=True, text=True,
                    )
                    if "<body>guide-ok</body>" not in result.stdout:
                        raise SystemExit(f"Browser checks failed for {lang}: {result.stdout[:300]}")
                    print(f"Verified local interactions in {lang}")
            finally:
                server.shutdown()


if __name__ == "__main__":
    main()
