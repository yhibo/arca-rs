"use strict";

const es = document.documentElement.lang.startsWith("es");
const byId = (id) => document.getElementById(id);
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

const fold = (s) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();

// Keep the same section, including an operation deep link, across languages.
function updateLanguage() {
  const hash = location.hash;
  const known = byId(hash.slice(1)) || (byId("operations") && hash.startsWith("#operations/"));
  document.querySelector("a.language").hash = known ? hash : "";
}
window.addEventListener("hashchange", updateLanguage);
updateLanguage();

// Without JavaScript, all section links stay in the document flow.
function enableNavigation() {
  const toggle = document.querySelector(".nav-toggle");
  const sections = byId("sections");
  const expanded = () => toggle.getAttribute("aria-expanded") === "true";
  const closeMenu = () => toggle.setAttribute("aria-expanded", "false");
  toggle.hidden = false;
  toggle.addEventListener("click", () => toggle.setAttribute("aria-expanded", String(!expanded())));
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && expanded() && toggle.offsetHeight) {
      closeMenu();
      toggle.focus();
    }
  });
  document.addEventListener("click", (event) => {
    if (expanded() && !toggle.contains(event.target)) closeMenu();
  });
  document.addEventListener("focusin", (event) => {
    if (!toggle.contains(event.target) && !sections.contains(event.target)) closeMenu();
  });
}
enableNavigation();
