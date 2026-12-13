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
