"use strict";

// The Andes are always a normal CSS background. Only the sky needs scripting.
function lightSky() {
  const ridge = document.querySelector(".horizon");
  const hero = ridge.parentElement;
  const demo = hero.querySelector("video");
  const canvas = document.createElement("canvas");
  const ctx = canvas.getContext("2d");
  if (!ctx || !window.ResizeObserver || !window.IntersectionObserver) return;
  canvas.className = "sky";
  canvas.setAttribute("aria-hidden", "true");
  hero.prepend(canvas);

  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "sky-motion";
  toggle.innerHTML = `<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true" fill="currentColor">
    <path d="M4 3h2.7v10H4zm5.3 0H12v10H9.3z"/><path d="M4 2.5 13 8l-9 5.5z"/></svg>`;
  hero.append(toggle);

  let paused = false, visible = false, frame = 0, last = 0, time = 0;
  let width, height, stars;
  const cursor = { x: 0, y: 0, weight: 0, inside: false };
  const pointer = { x: 0, y: 0 };
  const glint = new Path2D("M0-1Q.08-.08.83 0Q.08.08 0 1Q-.08.08-.83 0Q-.08-.08 0-1");
  // Cache the light bloom rather than blurring each star on each frame.
  const halo = document.createElement("canvas");
  halo.width = halo.height = 48;
  const light = halo.getContext("2d");
  const glow = light.createRadialGradient(24, 24, 0, 24, 24, 24);
  glow.addColorStop(0, "#bcefff95");
  glow.addColorStop(.3, "#69bfff36");
  glow.addColorStop(1, "#3d86ff00");
  light.fillStyle = glow;
  light.fillRect(0, 0, 48, 48);

  function size() {
    width = hero.clientWidth;
    height = ridge.offsetTop + ridge.offsetHeight * .62;
    toggle.style.top = ridge.offsetTop + ridge.offsetHeight - 48 + "px";
    const scale = Math.min(devicePixelRatio, 2, Math.sqrt(2800000 / (width * height)));
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(height * scale);
    canvas.style.height = height + "px";
    ctx.setTransform(scale, 0, 0, scale, 0, 0);

    // A fixed seed keeps the same sky across languages, resizing and navigation.
    let seed = 149;
    const random = () => (seed = seed * 16807 % 2147483647) / 2147483647;
    const count = Math.min(620, Math.ceil(width * height / 1600));
    stars = Array.from({length: count}, (_, i) => ({
      x: random() * (width + 24) - 12, y: random() * (height + 16) - 8,
      depth: random(), phase: 6.28 * random(), bright: i % 23 === 0,
      color: i % 13 === 0 ? "#ffe2a6" : i % 3 === 0 ? "#a0dcff" : "#d7edff",
    }));
    draw();
  }
  function draw() {
    if (!stars) return;
    const c = cursor;
    ctx.clearRect(0, 0, width, height);
    const neighbors = [];
    for (const star of stars) {
      const z = star.depth;
      const x = star.x + (c.x / width - .5) * z * c.weight * 20;
      const y = star.y + (c.y / height - .5) * z * c.weight * 14;
      const distance = c.weight ? Math.hypot(c.x - x, c.y - y) : Infinity;
      const proximity = Math.max(0, 1 - distance / 135) * c.weight;
      if (proximity > .12) neighbors.push({x, y, proximity, distance});
      const pulse = Math.sin(time * (.7 + z) + star.phase);
      const radius = .38 + z * z * .73 + proximity * 1.15;
      ctx.globalAlpha = Math.min(1, (.42 + z * .32) * (.76 + .24 * pulse) + proximity);
      ctx.fillStyle = star.color;
      if (star.bright) {
        const size = 2.4 + radius * 2.2 + pulse * 1.35;
        ctx.drawImage(halo, x - size * 3, y - size * 3, size * 6, size * 6);
        ctx.save();
        ctx.translate(x, y);
        ctx.scale(size, size);
        ctx.fill(glint);
        ctx.restore();
      } else {
        ctx.beginPath();
        ctx.arc(x, y, radius, 0, 2 * Math.PI);
        ctx.fill();
      }
    }
    // Connect nearby stars only while the pointer explores the sky.
    const cluster = neighbors.sort((a, b) => a.distance - b.distance).slice(0, 7);
    ctx.strokeStyle = "#91dfff";
    ctx.lineWidth = .8;
    for (const [i, a] of cluster.entries()) {
      for (const b of cluster.slice(0, i)) {
        const weight = 1 - Math.hypot(a.x - b.x, a.y - b.y) / 96;
        if (weight <= 0) continue;
        ctx.globalAlpha = Math.min(1, 1.5 * weight * Math.min(a.proximity, b.proximity));
        ctx.beginPath();
        ctx.moveTo(a.x, a.y);
        ctx.lineTo(b.x, b.y);
        ctx.stroke();
      }
    }

    // One passing meteor, with a tapered tail that fades before the peaks.
    const t = time % 11 / 1.65;
    if (t > 0 && t < 1) {
      const length = Math.min(180, width * .22);
      const x = width * (width < 920 ? .95 : .49) - length * 1.6 * t;
      const y = height * (Math.floor(time / 11) % 2 ? .55 : .02) + length * .62 * t;
      const trail = ctx.createLinearGradient(x, y, x + length, y - length * .39);
      trail.addColorStop(0, "#e1fbff");
      trail.addColorStop(.25, "#85d1ff9c");
      trail.addColorStop(1, "#589dff00");
      ctx.globalAlpha = Math.sin(Math.PI * t);
      ctx.fillStyle = trail;
      ctx.beginPath();
      ctx.moveTo(x, y - 1);
      ctx.lineTo(x + length, y - length * .39);
      ctx.lineTo(x, y + 1);
      ctx.fill();
      ctx.fillStyle = "#f4fcff";
      ctx.beginPath();
      ctx.arc(x, y, 1.65, 0, 2 * Math.PI);
      ctx.fill();
    }
  }
  function tick(now) {
    frame = requestAnimationFrame(tick);
    const moving = Math.abs(cursor.weight - Number(cursor.inside)) > .01 ||
      (cursor.inside && Math.hypot(pointer.x - cursor.x, pointer.y - cursor.y) > .5);
    // Between shooting stars only a slow shimmer remains.
    if (!moving && now - last < (time % 11 < 1.65 ? 30 : 80)) return;
    const dt = Math.min((now - last) / 1000, .12);
    last = now;
    time += dt;
    const blend = 1 - Math.exp(-dt * 8);
    cursor.weight += (Number(cursor.inside) - cursor.weight) * blend;
    if (cursor.weight < .001) cursor.weight = 0;
    cursor.x += (pointer.x - cursor.x) * blend;
    cursor.y += (pointer.y - cursor.y) * blend;
    draw();
  }
  function update() {
    cancelAnimationFrame(frame);
    toggle.hidden = reduced.matches;
    toggle.classList.toggle("paused", paused);
    toggle.title = paused ? (es ? "Animar el cielo" : "Animate sky") : (es ? "Pausar el cielo" : "Pause sky");
    toggle.setAttribute("aria-label", toggle.title);
    if (reduced.matches) {
      cursor.weight = time = 0;
      draw();
    } else if (!paused && visible && !document.hidden && !document.fullscreenElement &&
               (!demo || demo.paused)) {
      last = performance.now();
      frame = requestAnimationFrame(tick);
    }
  }
  hero.addEventListener("pointermove", event => {
    if (event.pointerType !== "mouse") return;
    const rect = canvas.getBoundingClientRect();
    pointer.x = event.clientX - rect.left;
    pointer.y = event.clientY - rect.top;
    cursor.inside = pointer.y < height && !event.target.closest(".cli-player, .editor");
  });
  hero.addEventListener("pointerleave", () => cursor.inside = false);
  toggle.addEventListener("click", () => { paused = !paused; update(); });
  reduced.addEventListener("change", update);
  document.addEventListener("visibilitychange", update);
  document.addEventListener("fullscreenchange", update);
  for (const event of ["play", "pause"]) hero.addEventListener(event, update, true);
  new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; update(); }).observe(canvas);
  new ResizeObserver(size).observe(hero);
  size();
  update();
}
lightSky();
