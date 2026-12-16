"use strict";

const es = document.documentElement.lang.startsWith("es");
const byId = (id) => document.getElementById(id);
const editorCopy = document.querySelector(".editor .clip");
const tabs = document.querySelectorAll("[data-file]");

function selectFile(selected) {
  for (const tab of tabs) {
    tab.setAttribute("aria-pressed", tab === selected);
    byId(tab.dataset.file).hidden = tab !== selected;
  }
  editorCopy.dataset.copy = selected.dataset.file;
}

for (const tab of tabs) tab.addEventListener("click", () => selectFile(tab));
selectFile(tabs[0]);

let feedbackTimer;
function enableCopy(button, getTarget, label = false) {
  if (!navigator.clipboard?.writeText) return;
  button.hidden = false;
  const original = button.textContent;
  let timer;
  button.addEventListener("click", async () => {
    const target = getTarget();
    const feedback = byId("feedback");
    clearTimeout(timer);
    clearTimeout(feedbackTimer);
    feedback.className = "sr";
    try {
      await navigator.clipboard.writeText(target.textContent);
      const done = es ? "Copiado" : "Copied";
      if (label) button.textContent = done;
      else button.dataset.done = done;
      feedback.textContent = done;
    } catch {
      window.getSelection()?.selectAllChildren(target);
      feedback.textContent = es ? "Copiá el texto seleccionado" : "Copy the selected text";
      feedback.className = "manual";
    }
    timer = setTimeout(() => {
      if (label) button.textContent = original;
      else delete button.dataset.done;
    }, 2000);
    feedbackTimer = setTimeout(() => {
      feedback.className = "sr";
      feedback.textContent = "";
    }, 2000);
  });
}
for (const button of document.querySelectorAll(".clip")) {
  enableCopy(button, () => byId(button.dataset.copy));
}

// Search entirely in the browser. All service links are in the original HTML.
const finder = byId("finder");
const query = byId("query");
const feature = byId("feature");
const expand = document.querySelector(".expand");
const fold = (s) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
const services = Array.from(document.querySelectorAll("#catalog tbody tr"), (row) => ({
  row,
  terms: fold([row.dataset.alias, row.dataset.feature,
    row.querySelector("a").textContent, row.querySelector("code").textContent].join(" "))
}));
const previewSize = 8;
let expanded = false;

function filter() {
  const parts = fold(query.value.trim()).split(/\s+/);
  const filtering = !!(feature.value || query.value.trim());
  let count = 0;
  for (const { row, terms } of services) {
    const matches = (!feature.value || row.dataset.feature === feature.value)
      && parts.every((part) => terms.includes(part));
    if (matches) count++;
    row.hidden = !matches || (!filtering && !expanded && count > previewSize);
  }
  byId("empty").hidden = count !== 0;
  expand.hidden = filtering || expanded || count <= previewSize;
  const shown = expand.hidden ? count : previewSize;
  const unit = es
    ? (shown === 1 ? "servicio visible" : "servicios visibles")
    : (shown === 1 ? "service shown" : "services shown");
  byId("matches").textContent = `${shown} ${unit}`;
}

finder.hidden = false;
finder.addEventListener("submit", (event) => event.preventDefault());
query.addEventListener("input", filter);
feature.addEventListener("change", filter);
expand.addEventListener("click", () => {
  expanded = true;
  filter();
  services[previewSize].row.querySelector("a").focus({ preventScroll: true });
});
document.addEventListener("keydown", (event) => {
  if (event.key !== "/" || event.ctrlKey || event.altKey || event.metaKey ||
      event.target.matches("input, textarea, select, [contenteditable]")) return;
  event.preventDefault();
  query.focus();
});
filter();

// Generate a dependency from the same features and counts as the directory.
const modules = [...byId("modules").querySelectorAll("input")];
function dependency(groups) {
  const features = groups.length ? " features = [" + groups.map((group) => JSON.stringify(group)).join(", ") + "]," : "";
  return 'arca-rs = { version = "0.1.0",' + features + ' default-features = false }';
}
function compose() {
  const selected = modules.filter((box) => box.checked).map((box) => box.value);
  const enabled = services.filter(({row}) => row.dataset.feature === "core" || selected.includes(row.dataset.feature));
  const operations = enabled.reduce((total, {row}) => total + Number(row.cells[2].textContent), 0);
  byId("recipe-code").textContent = "[dependencies]\n" + dependency(selected);
  byId("recipe-count").textContent = es
    ? `${enabled.length} servicios · ${operations} operaciones`
    : `${enabled.length} services · ${operations} operations`;
}
byId("modules").addEventListener("change", compose);
byId("recipe-reset").addEventListener("click", () => {
  for (const box of modules) box.checked = box.defaultChecked;
  compose();
});
enableCopy(byId("recipe-copy"), () => byId("recipe-code"), true);
compose();
byId("setup").hidden = false;
document.querySelector(".waypoints").hidden = false;

// Keep all examples available in the source when scripting is disabled.
const exercises = [...byId("lab-options").querySelectorAll("button")];
function selectExercise(selected) {
  for (const button of exercises) {
    button.setAttribute("aria-pressed", button === selected);
    byId(button.getAttribute("aria-controls")).hidden = button !== selected;
  }
}
for (const button of exercises) {
  const demo = byId(button.getAttribute("aria-controls"));
  demo.querySelector("h4").className = "sr";
  button.addEventListener("click", () => selectExercise(button));
  enableCopy(demo.querySelector("button"), () => demo.querySelector("code"), true);
}
selectExercise(exercises[0]);
byId("lab-options").hidden = false;

// The index is generated at deployment from the checked, public coverage table.
// If the index is unavailable, the static matrix and library links still work.
const indexUrl = new URL("operations.json", document.currentScript.src);
const panel = byId("op-panel");
const operationQuery = byId("op-query");
const kindSelect = byId("op-kind");
const statusSelect = byId("op-status");

function showOperations(index) {
  const kinds = { read: es ? "Lectura" : "Read", write: es ? "Posible escritura" : "Possible write", login: "WSAA" };
  const evidence = {
    "Pass": ["pass", es ? "Control aprobado" : "Check passed"],
    "No": ["unchecked", es ? "Sin llamada" : "No recorded call"],
    "Private check": ["called", es ? "Consulta privada" : "Private check"],
    "Synthetic check": ["called", es ? "Consulta sintética" : "Synthetic check"],
  };
  const issues = {
    "Service errors": "Errores del servicio",
    "No usable list": "Sin lista utilizable",
    "Catalog not validated": "Catálogo sin validar",
    "No usable data": "Sin datos utilizables",
    "Connect failed": "Falló la conexión",
  };
  const data = [];
  for (const { row } of services) {
    const service = row.querySelector("code").textContent;
    const group = row.dataset.feature;
    const href = row.querySelector("a").href;
    for (const [method, kind, live, candidates] of index[service]) {
      const [status, result] = evidence[live] || ["issue", es ? "Sin validar" : "Not validated"];
      data.push({ service, method, kind, candidates, status, result, live, href, group,
        terms: fold([service, method, group].join(" ")) });
    }
  }

  const text = (tag, content) => {
    const item = document.createElement(tag);
    item.textContent = content;
    return item;
  };
  const list = byId("op-results");
  const size = 5;
  let start = 0;
  const language = document.querySelector("a.language");
  const otherLanguage = language.getAttribute("href").split("#")[0];
  const clear = byId("op-clear");
  const route = (service, method) => "#operations/" + service + "/" + encodeURIComponent(method);
  let exact;
  function redraw() {
    const terms = fold(operationQuery.value.trim()).split(/\s+/);
    const found = exact ? [exact] : data.filter((entry) => (!kindSelect.value || kindSelect.value === entry.kind)
      && (!statusSelect.value || statusSelect.value === entry.status)
      && terms.every((term) => entry.terms.includes(term)));
    const end = Math.min(start + size, found.length);
    const rows = [];
    for (const op of found.slice(start, end)) {
      const details = document.createElement("details");
      const head = document.createElement("summary");
      const title = text("code", op.method);
      title.prepend(text("span", op.service + " / "));
      const badge = text("span", op.result);
      badge.className = "op-badge " + op.status;
      head.append(title, badge);
      const note = text("p", kinds[op.kind] + (op.status === "issue" ? " · " + (es ? issues[op.live] || op.live : op.live) : ""));
      if (op.service === "wsrgiva" && op.kind === "write") note.append(es
        ? ". Puede generar una comunicación digital al contribuyente. Evitá reenviarla sin confirmar el resultado."
        : ". This may send a digital notice to the taxpayer. Confirm the outcome before resubmitting.");
      else if (op.service === "wutidestinaciones" && op.kind === "write") note.append(es
        ? ". Puede retirar la novedad de la lista de pendientes. Conciliá antes de repetir la consulta."
        : ". May consume a pending notification. Reconcile before repeating this lookup.");
      else if (op.service === "wsfecredsca" && op.method === "consultarFacturasAceptadas") note.append(es
        ? ". Consultar facturas disponibles puede pasarlas a pendientes de recepción."
        : ". Querying available invoices can move them to pending receipt.");
      else if (op.kind === "write") note.append(es
        ? ". Si se pierde la respuesta, conciliá antes de volver a emitir."
        : ". Reconcile a lost response before considering a new submission.");
      const dep = text("code", dependency(op.group === "core" ? [] : [op.group]));
      const actions = document.createElement("div");
      actions.className = "op-actions";
      const copy = text("button", es ? "Copiar dependencia" : "Copy dependency");
      copy.hidden = true;
      enableCopy(copy, () => dep, true);
      const link = text("a", es ? "Módulo en docs.rs ↗" : "Module on docs.rs ↗");
      link.href = op.href;
      const direct = text("a", es ? "Enlace directo" : "Permalink");
      direct.href = route(op.service, op.method);
      actions.append(copy, direct, link);
      details.append(head, note);
      if (op.kind === "write") {
        const guidance = document.createElement("div");
        guidance.className = "recovery";
        if (op.candidates.length) {
          guidance.append(text("strong", es ? "Consultas para cotejar el envío" : "Lookups to check the submission"));
          guidance.append(text("p", es
            ? "Usá la referencia y la modalidad originales. Una respuesta vacía deja el caso pendiente."
            : "Match the original reference and document type. An empty result leaves the case open."));
          for (const method of op.candidates) {
            const candidate = text("a", method);
            candidate.href = route(op.service, method);
            guidance.append(candidate);
          }
        } else {
          guidance.append(text("strong", es ? "Revisión manual" : "Manual review"));
          guidance.append(text("p", es
            ? "Conservá la solicitud y consultá al responsable con la referencia original. Evitá repetir el envío."
            : "Keep the request and ask the operator to check the original reference. Avoid resubmitting."));
        }
        details.append(guidance);
      }
      details.append(dep, actions);
      details.open = Boolean(exact);
      rows.push(details);
    }
    list.replaceChildren(...rows);
    clear.hidden = !(operationQuery.value || kindSelect.value || statusSelect.value);
    const total = es ? " de " : " of ";
    byId("op-count").textContent = found.length
      ? (start + 1) + "–" + end + total + found.length
      : (es ? "Sin coincidencias. Revisá los filtros." : "No matches. Check the filters.");
    byId("op-prev").disabled = start === 0;
    byId("op-next").disabled = end === found.length;
  }
  byId("op-prev").addEventListener("click", () => { start -= size; redraw(); });
  byId("op-next").addEventListener("click", () => { start += size; redraw(); });
  function reset() {
    exact = undefined;
    start = 0;
    if (location.hash.startsWith("#operations/")) {
      history.replaceState(null, "", "#operations");
    }
    language.setAttribute("href", otherLanguage);
    redraw();
  }
  for (const node of [operationQuery, kindSelect, statusSelect]) {
    node.addEventListener("input", reset);
  }
  clear.addEventListener("click", () => {
    operationQuery.value = kindSelect.value = statusSelect.value = "";
    reset();
    operationQuery.focus();
  });
  function followLink() {
    const match = data.find((op) => route(op.service, op.method) === location.hash);
    if (!match && !exact) return;
    exact = match;
    start = 0;
    operationQuery.value = match ? match.service + " " + match.method : "";
    statusSelect.value = kindSelect.value = "";
    language.setAttribute("href", otherLanguage + (match || location.hash === "#cli" ? location.hash : ""));
    redraw();
    if (match) {
      list.querySelector("summary").focus({preventScroll: true});
      list.scrollIntoView({block: "start"});
    }
  }
  window.addEventListener("hashchange", followLink);
  redraw();
  panel.hidden = false;
  followLink();
}

function loadOperations() {
  fetch(indexUrl, { credentials: "omit" }).then((response) => {
    if (!response.ok) throw new Error("index");
    return response.json();
  }).then(showOperations).catch(() => {
    panel.hidden = true;
  });
}
if ("IntersectionObserver" in window && !location.hash.startsWith("#operations/")) {
  // A nested operation route has no element to scroll to until the index
  // exists. Load it on an in-page navigation even far from the catalog.
  let requested = false;
  function requestIndex() {
    if (requested) return;
    requested = true;
    observer.disconnect();
    window.removeEventListener("hashchange", onRoute);
    loadOperations();
  }
  function onRoute() {
    if (location.hash.startsWith("#operations/")) requestIndex();
  }
  const observer = new IntersectionObserver((entries) => {
    if (entries.some((entry) => entry.isIntersecting)) requestIndex();
  }, { rootMargin: "500px 0px" });
  window.addEventListener("hashchange", onRoute);
  observer.observe(byId("operations"));
} else {
  loadOperations();
}

// The walkthrough remains readable as a sequence without JS.
function terminalTour() {
  const selector = byId("cli-steps");
  const steps = [...selector.querySelectorAll("button")];
  const panes = steps.map((button) => byId(button.getAttribute("aria-controls")));
  const previous = byId("cli-back");
  const next = byId("cli-next");
  const language = document.querySelector("a.language");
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
  for (const button of document.querySelectorAll(".cli-command button")) {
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
  function follow() {
    if (location.hash === "#cli") language.hash = "#cli";
    else if (language.hash === "#cli") language.hash = "";
  }
  window.addEventListener("hashchange", follow);
  follow();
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
