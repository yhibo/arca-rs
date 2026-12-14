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

if (navigator.clipboard?.writeText) {
  for (const button of document.querySelectorAll(".clip")) {
    button.hidden = false;
    let timer;
    button.addEventListener("click", async () => {
      const target = byId(button.dataset.copy);
      const feedback = byId("feedback");
      clearTimeout(timer);
      try {
        await navigator.clipboard.writeText(target.textContent);
        button.dataset.done = es ? "Copiado" : "Copied";
        feedback.textContent = button.dataset.done;
      } catch {
        window.getSelection()?.selectAllChildren(target);
        feedback.textContent = es ? "Copiá el texto seleccionado" : "Copy the selected text";
        feedback.className = "manual";
      }
      timer = setTimeout(() => {
        delete button.dataset.done;
        feedback.className = "sr";
        feedback.textContent = "";
      }, 2000);
    });
  }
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
    for (const [method, kind, live] of index[service]) {
      const [status, result] = evidence[live] || ["issue", es ? "Sin validar" : "Not validated"];
      data.push({ service, method, kind, status, result, live, href, group,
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
  function redraw() {
    const terms = fold(operationQuery.value.trim()).split(/\s+/);
    const found = data.filter((entry) => (!kindSelect.value || kindSelect.value === entry.kind)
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
      const features = op.group === "core" ? "" : ' features = ["' + op.group + '"],';
      const dep = text("code", 'arca-rs = { version = "0.1.0",' + features + ' default-features = false }');
      const link = text("a", es ? "Abrir el módulo en docs.rs ↗" : "Open module on docs.rs ↗");
      link.href = op.href;
      details.append(head, note, dep, link);
      rows.push(details);
    }
    list.replaceChildren(...rows);
    const total = es ? " de " : " of ";
    byId("op-count").textContent = found.length
      ? (start + 1) + "–" + end + total + found.length
      : (es ? "Sin coincidencias. Revisá los filtros." : "No matches. Check the filters.");
    byId("op-prev").disabled = start === 0;
    byId("op-next").disabled = end === found.length;
  }
  byId("op-prev").addEventListener("click", () => { start -= size; redraw(); });
  byId("op-next").addEventListener("click", () => { start += size; redraw(); });
  for (const node of [operationQuery, kindSelect, statusSelect]) {
    node.addEventListener("input", () => { start = 0; redraw(); });
  }
  redraw();
  panel.hidden = false;
}

function loadOperations() {
  fetch(indexUrl, { credentials: "omit" }).then((response) => {
    if (!response.ok) throw new Error("index");
    return response.json();
  }).then(showOperations).catch(() => {
    panel.hidden = true;
  });
}
if ("IntersectionObserver" in window) {
  const observer = new IntersectionObserver((entries) => {
    if (entries.some((entry) => entry.isIntersecting)) {
      observer.disconnect();
      loadOperations();
    }
  }, { rootMargin: "500px 0px" });
  observer.observe(byId("operations"));
} else {
  loadOperations();
}
