"use strict";

// The walkthrough remains readable as a sequence without JS.
function terminalTour() {
  const selector = byId("cli-steps");
  const steps = [...selector.querySelectorAll("button")];
  const panes = steps.map((button) => byId(button.getAttribute("aria-controls")));
  const previous = byId("cli-back");
  const next = byId("cli-next");
  const route = byId("cli-route");
  const choices = [...route.querySelectorAll("input")];
  function chooseRoute() {
    for (const choice of choices) {
      byId(choice.getAttribute("aria-controls")).hidden = !choice.checked;
    }
  }
  route.addEventListener("change", chooseRoute);
  chooseRoute();
  route.hidden = false;
  let selected = 0;
  function show(index) {
    selected = (index + steps.length) % steps.length;
    for (const [i, tab] of steps.entries()) {
      tab.setAttribute("aria-selected", String(i === selected));
      tab.tabIndex = i === selected ? 0 : -1;
      panes[i].hidden = i !== selected;
    }
    previous.disabled = selected === 0;
    next.textContent = selected === steps.length - 1
      ? (es ? "Reiniciar ↺" : "Restart ↺") : (es ? "Siguiente →" : "Next →");
    byId("cli-progress").textContent = es
      ? `Paso ${selected + 1} de ${steps.length}` : `Step ${selected + 1} of ${steps.length}`;
  }
  selector.setAttribute("role", "tablist");
  const direction = matchMedia("(max-width: 920px)");
  const orient = () => selector.setAttribute("aria-orientation", direction.matches ? "horizontal" : "vertical");
  orient();
  direction.addEventListener("change", orient);
  for (const [i, button] of steps.entries()) {
    button.setAttribute("role", "tab");
    panes[i].setAttribute("role", "tabpanel");
    panes[i].setAttribute("aria-labelledby", button.id);
    panes[i].tabIndex = 0;
    button.addEventListener("click", () => show(i));
    button.addEventListener("keydown", (event) => {
      if (event.altKey || event.ctrlKey || event.metaKey) return;
      const targets = {ArrowRight: i + 1, ArrowDown: i + 1, ArrowLeft: i - 1, ArrowUp: i - 1, Home: 0, End: steps.length - 1};
      if (!Object.hasOwn(targets, event.key)) return;
      event.preventDefault();
      show(targets[event.key]);
      steps[selected].focus();
    });
  }
  for (const button of document.querySelectorAll(".cli-command button, .shell button")) {
    enableCopy(button, () => button.previousElementSibling, true);
  }
  function advance(delta) {
    show(selected + delta);
    if (selector.getBoundingClientRect().top < 0) {
      selector.scrollIntoView({block: "start"});
    }
  }
  previous.addEventListener("click", () => {
    advance(-1);
    if (previous.disabled) next.focus({preventScroll: true});
  });
  next.addEventListener("click", () => advance(1));
  show(0);
  selector.hidden = previous.parentElement.hidden = false;
}
terminalTour();

// Each link also opens the original file without scripting or in a new tab.
const movie = byId("frame-tour");
const views = document.querySelectorAll(".cli-player [data-frame]");
for (const link of views) {
  link.addEventListener("click", (event) => {
    if (event.button || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
    event.preventDefault();
    if (link.dataset.frame !== "tour") movie.pause();
    for (const item of views) {
      const current = item === link;
      byId("frame-" + item.dataset.frame).hidden = !current;
      if (current) item.setAttribute("aria-current", "true");
      else item.removeAttribute("aria-current");
    }
  });
}

// The static table and explanations remain available without scripting.
function enableTemplates() {
  const table = byId("types");
  const buttons = [];
  // Published builds use letters for the original domestic invoice templates.
  const invoiceLetters = {1: "A", 6: "B", 11: "C"};
  const families = ["domestic", "export", "credit"];
  function choose(button) {
    for (const choice of buttons) choice.setAttribute("aria-pressed", String(choice === button));
    const cell = button.closest("td");
    const row = cell.parentElement;
    const kind = table.rows[0].cells[cell.cellIndex].textContent;
    byId("type-name").textContent = kind + " " + row.cells[0].textContent;
    byId("type-code").textContent = invoiceLetters[button.textContent] || button.textContent;
    for (const family of families) byId(family).hidden = row.dataset.family !== family;
    byId("note").hidden = ![2, 3].includes(cell.cellIndex);
  }
  for (const cell of table.querySelectorAll("tbody td")) {
    if (!/^\d+$/.test(cell.textContent)) continue;
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = cell.textContent;
    button.addEventListener("click", () => {
      choose(button);
      if (byId("type-code").getBoundingClientRect().bottom > innerHeight) {
        byId("type-code").scrollIntoView({block: "center"});
      }
    });
    buttons.push(button);
    cell.replaceChildren(button);
  }
  table.caption.textContent = es
    ? "Elegí un código para ver la plantilla"
    : "Choose a code to see its template";
  choose(buttons.find((button) => invoiceLetters[button.textContent] === byId("type-code").textContent));
}
enableTemplates();

const search = byId("reference-search");
const groups = [...byId("commands").querySelectorAll("details")].map((item) => ({
  item,
  text: fold(item.textContent),
}));
function filterCommands() {
  const terms = fold(search.value.trim()).split(/\s+/);
  const filtering = Boolean(terms[0]);
  let count = 0;
  for (const group of groups) {
    group.item.hidden = !terms.every((term) => group.text.includes(term));
    if (filtering) {
      group.wasOpen ??= group.item.open;
      group.item.open = !group.item.hidden;
    } else if (group.wasOpen !== undefined) {
      group.item.open = group.wasOpen;
      delete group.wasOpen;
    }
    if (!group.item.hidden) count++;
  }
  const summary = es ? "Grupos encontrados" : "Matching groups";
  const empty = es ? "Sin resultados. Probá otra palabra." : "No results. Try another term.";
  byId("reference-result").textContent = !filtering ? "" : count ? summary + " · " + count : empty;
}
search.addEventListener("input", filterCommands);
byId("reference-filter").hidden = false;
filterCommands();

// Fragment navigation to a collapsed disclosure should also reveal the build steps.
function showBuild() {
  if (location.hash === "#build") byId("build").open = true;
}
window.addEventListener("hashchange", showBuild);
for (const link of document.querySelectorAll('a[href="#build"]')) {
  link.addEventListener("click", () => byId("build").open = true);
}
showBuild();
