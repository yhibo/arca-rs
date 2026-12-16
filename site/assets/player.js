"use strict";

// Both recordings are silent. Keep native playback unless the custom controls are ready.
document.querySelectorAll(".movie > video").forEach((video, _, recordings) => {
  video.addEventListener("play", () => {
    for (const other of recordings) {
      if (other !== video && !other.paused) other.pause();
    }
  });
  const movie = video.parentElement;
  const duration = Number(movie.dataset.duration);
  if (video.error || !video.canPlayType('video/mp4; codecs="avc1.640028"')) return;
  if (!(duration > 0) || !movie.dataset.chapters) return;

  const starts = [0, ...movie.dataset.chapters.split(" ").map(Number)];
  const names = movie.dataset.titles?.split("|") || [];
  if (names.length !== starts.length) return;
  const bar = document.createElement("div");
  bar.className = "movie-controls";
  bar.setAttribute("role", "group");
  bar.setAttribute("aria-label", video.getAttribute("aria-label"));
  bar.innerHTML = `
    <button type="button" class="movie-toggle">
      <svg aria-hidden="true" viewBox="0 0 20 20" width="18" height="18" fill="currentColor">
        <path d="M5 4a1.3 1.3 0 0 1 2-1.1l9 6a1.3 1.3 0 0 1 0 2.2l-9 6A1.3 1.3 0 0 1 5 16Z"/>
        <path d="M4 3h4.5v14H4zm7.5 0H16v14h-4.5z"/>
      </svg>
    </button>
    <div class="movie-timeline">
      <div class="movie-track" aria-hidden="true"></div>
      <span class="movie-hint" aria-hidden="true" hidden></span>
      <input class="movie-seek" type="range" min="0" step="0.01" value="0">
    </div>
    <span class="movie-time" aria-hidden="true"></span>
    <button type="button" class="movie-chapter" aria-expanded="false">
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true">
        <path d="M6 4h8M6 8h8m-8 4h8M2 4h.5M2 8h.5M2 12h.5"/>
      </svg>
      <span></span>
      <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="m4 10 4-4 4 4"/></svg>
    </button>
    <div class="movie-list" role="group" hidden></div>
    <button type="button" class="movie-fullscreen">
      <svg aria-hidden="true" viewBox="0 0 20 20" width="18" height="18" fill="none"
           stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
        <path d="M3 8V3h5m4 0h5v5m0 4v5h-5m-4 0H3v-5"/>
        <path d="M8 3v5H3m14 0h-5V3m0 14v-5h5M3 12h5v5"/>
      </svg>
    </button>`;
  const toggle = bar.querySelector(".movie-toggle");
  const full = bar.querySelector(".movie-fullscreen");
  const slider = bar.querySelector(".movie-seek");
  const track = bar.querySelector(".movie-track");
  const time = bar.querySelector(".movie-time");
  slider.max = duration;
  slider.setAttribute("aria-label", es ? "Posición del video" : "Video position");
  const chapterButton = bar.querySelector(".movie-chapter");
  const title = chapterButton.querySelector("span");
  const list = bar.querySelector(".movie-list");
  const hint = bar.querySelector(".movie-hint");
  list.id = video.id + "-chapters";
  list.setAttribute("aria-label", es ? "Capítulos" : "Chapters");
  chapterButton.setAttribute("aria-controls", list.id);
  for (const at of starts.slice(1)) {
    const marker = document.createElement("i");
    marker.style.left = at / duration * 100 + "%";
    track.append(marker);
  }
  const listeners = new AbortController();
  const options = {signal: listeners.signal};
  function fallback() {
    listeners.abort();
    video.controls = true;
    bar.remove();
  }
  function playPause() {
    if (video.paused) {
      video.play().catch(error => {
        if (error.name !== "AbortError") fallback();
      });
    } else video.pause();
  }
  function playState() {
    toggle.classList.toggle("is-active", !video.paused);
    toggle.title = video.paused ? (es ? "Reproducir" : "Play") : (es ? "Pausar" : "Pause");
    toggle.setAttribute("aria-label", toggle.title);
  }
  const clock = t => Math.floor(t / 60) + ":" + String(Math.floor(t % 60)).padStart(2, "0");
  time.dataset.total = clock(duration);
  const chapterAt = at => starts.filter(start => start <= at).length - 1;
  let chapter = -1;
  const items = names.map((name, i) => {
    const button = document.createElement("button");
    button.type = "button";
    const timestamp = document.createElement("span");
    timestamp.textContent = clock(starts[i]);
    button.append(timestamp, name);
    list.append(button);
    button.addEventListener("click", () => {
      closeList(true);
      seek(starts[i]);
    });
    return button;
  });
  function closeList(returnFocus = false) {
    list.hidden = true;
    chapterButton.setAttribute("aria-expanded", "false");
    if (returnFocus) chapterButton.focus({preventScroll: true});
  }
  chapterButton.addEventListener("click", () => {
    if (!list.hidden) return closeList();
    list.hidden = false;
    hint.hidden = true;
    chapterButton.setAttribute("aria-expanded", "true");
    const selected = items[chapter];
    list.scrollTop = selected.offsetTop - (list.clientHeight - selected.offsetHeight) / 2;
    selected.focus({preventScroll: true});
  });
  document.addEventListener("pointerdown", event => {
    if (!list.hidden && !list.contains(event.target) && !chapterButton.contains(event.target)) closeList();
  }, options);
  document.addEventListener("focusin", event => {
    if (!list.hidden && !list.contains(event.target) && event.target !== chapterButton) closeList();
  }, options);
  slider.addEventListener("pointermove", event => {
    if (!list.hidden) return;
    const rect = track.getBoundingClientRect();
    const x = Math.max(0, Math.min(rect.width, event.clientX - rect.left));
    const at = duration * x / rect.width;
    hint.textContent = clock(at) + "  ·  " + names[chapterAt(at)];
    hint.hidden = false;
    const inset = hint.offsetWidth / 2;
    hint.style.left = track.offsetLeft + Math.min(rect.width - inset, Math.max(inset, x)) + "px";
  });
  for (const type of ["pointerleave", "pointercancel", "pointerup"]) {
    slider.addEventListener(type, () => hint.hidden = true);
  }
  function progress() {
    const at = video.ended ? duration : video.currentTime;
    slider.value = at;
    track.style.setProperty("--played", at / duration * 100 + "%");
    return at;
  }
  let playbackFrame;
  function advance() {
    progress();
    if (!video.paused && !listeners.signal.aborted) playbackFrame = requestAnimationFrame(advance);
  }
  video.addEventListener("playing", () => {
    cancelAnimationFrame(playbackFrame);
    advance();
  }, options);
  function sync() {
    const at = progress();
    const label = clock(at);
    if (time.textContent !== label) {
      time.textContent = label;
      const elapsed = Math.floor(at);
      const total = Math.floor(duration);
      slider.setAttribute("aria-valuetext", es
        ? `${elapsed} de ${total} segundos` : `${elapsed} of ${total} seconds`);
    }
    const index = chapterAt(at);
    if (chapter !== index) {
      chapter = index;
      title.textContent = names[index];
      chapterButton.title = es ? "Ver capítulos" : "View chapters";
      chapterButton.setAttribute("aria-label", chapterButton.title + " · " + names[index]);
      items.forEach((item, i) => item.setAttribute("aria-current", String(i === index)));
      movie.dispatchEvent(new CustomEvent("chapterchange", {detail: chapter}));
    }
  }
  function seek(at) {
    if (!video.readyState) video.preload = "metadata";
    video.currentTime = Math.min(duration, Math.max(0, at));
    sync();
  }
  slider.addEventListener("input", () => seek(slider.valueAsNumber));
  bar.addEventListener("keydown", event => {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (!list.hidden && event.key === "Escape") {
      event.preventDefault();
      closeList(true);
      return;
    }
    const i = items.indexOf(event.target);
    if (i >= 0) {
      const next = {ArrowUp: i - 1, ArrowDown: i + 1, Home: 0, End: items.length - 1};
      if (Object.hasOwn(next, event.key)) {
        event.preventDefault();
        const target = items[(next[event.key] + items.length) % items.length];
        target.focus({preventScroll: true});
        list.scrollTop = target.offsetTop - (list.clientHeight - target.offsetHeight) / 2;
      }
      return;
    }
    if (event.key.toLowerCase() === "f" && !event.repeat && !full.hidden) {
      event.preventDefault();
      full.click();
      return;
    }
    const step = {ArrowLeft: -1, ArrowRight: 1, ArrowUp: 1, ArrowDown: -1};
    if (Object.hasOwn(step, event.key)) {
      event.preventDefault();
      seek(video.currentTime + step[event.key]);
    } else if (event.key === " " && event.target === slider) {
      event.preventDefault();
      if (!event.repeat) playPause();
    }
  });
  full.hidden = !document.fullscreenEnabled && !video.webkitEnterFullscreen;
  let changingScreen = false;
  let previousViewport;
  function fullscreenState() {
    const active = document.fullscreenElement === movie || !!video.webkitDisplayingFullscreen;
    closeList();
    hint.hidden = true;
    if (!active && previousViewport) {
      const {top, width} = previousViewport;
      previousViewport = null;
      const restore = () => {
        if (!document.fullscreenElement && innerWidth === width && Math.abs(scrollY - top) > 1) {
          window.scrollTo({top, behavior: "instant"});
        }
      };
      full.focus({preventScroll: true});
      restore();
      requestAnimationFrame(() => requestAnimationFrame(restore));
    }
    full.classList.toggle("is-active", active);
    full.title = active ? (es ? "Salir de pantalla completa" : "Exit fullscreen")
      : (es ? "Pantalla completa" : "Fullscreen");
    full.setAttribute("aria-label", full.title);
  }
  full.addEventListener("click", async () => {
    if (changingScreen) return;
    changingScreen = true;
    if (!document.fullscreenElement) previousViewport = {top: scrollY, width: innerWidth};
    try {
      if (document.fullscreenElement === movie) await document.exitFullscreen();
      else if (document.fullscreenEnabled) await movie.requestFullscreen();
      else video.webkitEnterFullscreen();
    } catch {
      // A denied or interrupted fullscreen request must not replace the player.
      previousViewport = null;
      fullscreenState();
    } finally {
      changingScreen = false;
    }
  });
  movie.addEventListener("fullscreenchange", fullscreenState, options);
  video.addEventListener("webkitbeginfullscreen", fullscreenState, options);
  video.addEventListener("webkitendfullscreen", fullscreenState, options);
  video.addEventListener("error", fallback, {capture: true, signal: listeners.signal});
  video.addEventListener("click", () => {
    toggle.focus({preventScroll: true});
    playPause();
  }, options);
  toggle.addEventListener("click", playPause);
  for (const event of ["play", "pause"]) video.addEventListener(event, playState, options);
  for (const event of ["timeupdate", "seeking", "ended"]) video.addEventListener(event, sync, options);
  playState();
  fullscreenState();
  sync();
  movie.append(bar);
  video.controls = false;
});
