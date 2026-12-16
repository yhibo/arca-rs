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

  const chapters = movie.dataset.chapters.split(" ").map(Number);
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
      <input class="movie-seek" type="range" min="0" step="0.01" value="0">
    </div>
    <span class="movie-time" aria-hidden="true"></span>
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
  for (const at of chapters) {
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
  let chapter = 0;
  function sync() {
    const at = video.ended ? duration : video.currentTime;
    slider.value = at;
    track.style.setProperty("--played", at / duration * 100 + "%");
    const label = clock(at) + " / " + clock(duration);
    if (time.textContent !== label) {
      time.textContent = label;
      const elapsed = Math.floor(at);
      const total = Math.floor(duration);
      slider.setAttribute("aria-valuetext", es
        ? `${elapsed} de ${total} segundos` : `${elapsed} of ${total} seconds`);
    }
    const index = chapters.filter(start => start <= at).length;
    if (chapter !== index) {
      chapter = index;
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
  function fullscreenState() {
    const active = document.fullscreenElement === movie;
    full.classList.toggle("is-active", active);
    full.title = active ? (es ? "Salir de pantalla completa" : "Exit fullscreen")
      : (es ? "Pantalla completa" : "Fullscreen");
    full.setAttribute("aria-label", full.title);
  }
  full.addEventListener("click", async () => {
    try {
      if (document.fullscreenElement === movie) await document.exitFullscreen();
      else if (document.fullscreenEnabled) await movie.requestFullscreen();
      else video.webkitEnterFullscreen();
    } catch {
      fallback();
    }
  });
  movie.addEventListener("fullscreenchange", fullscreenState, options);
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
