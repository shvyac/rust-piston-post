import init, { PostProcessor } from "../pkg/piston_post_core.js";
import { drawChart } from "./charts";
import { ColormapName, paintColorbar } from "./colormap";
import { EngineViewer, ViewMode } from "./viewer";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

const canvas = $<HTMLCanvasElement>("viewport");
const viewer = new EngineViewer(canvas);
const loading = $("loading");
const status = $("status");

let pp: PostProcessor;
let frame = 12;
let framePos = 12;
let playing = true;
let speed = 1;
let view: ViewMode = "assembly";
let field = "magnitude";
let cmap: ColormapName = "turbo";
let deform = 600;
let eigenPhase = 0;
let lastTs = 0;
let chartsCollapsed = false;

const series = {
  pressure: new Float32Array() as Float32Array,
  crown: new Float32Array() as Float32Array,
  skirt: new Float32Array() as Float32Array,
  eta: [] as Float32Array[],
  bearing: new Float32Array() as Float32Array,
  side: new Float32Array() as Float32Array,
  crank: new Float32Array() as Float32Array,
};

function setStatus(text: string): void {
  status.textContent = text;
}

function download(name: string, text: string, mime: string): void {
  const blob = new Blob([text], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  URL.revokeObjectURL(url);
}

function downloadDataUrl(name: string, url: string): void {
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
}

function fieldRange(): { min: number; max: number; title: string } {
  const manual = (document.querySelector('input[name="scale-mode"]:checked') as HTMLInputElement).value === "manual";
  const minEl = $<HTMLInputElement>("scale-min");
  const maxEl = $<HTMLInputElement>("scale-max");
  let min = 0;
  let max = 1;
  let title = "|u| (µm)";
  if (field === "axial") {
    min = pp.axial_min();
    max = pp.axial_max();
    title = "u_y (µm)";
  } else if (field === "radial") {
    min = pp.radial_min();
    max = pp.radial_max();
    title = "u_r (µm)";
  } else if (field === "von_mises") {
    min = pp.vm_min();
    max = pp.vm_max();
    title = "Von Mises (MPa)";
  } else {
    min = pp.mag_min();
    max = pp.mag_max();
  }
  if (manual) {
    const a = Number(minEl.value);
    const b = Number(maxEl.value);
    if (Number.isFinite(a) && Number.isFinite(b) && b > a) {
      min = a;
      max = b;
    }
  } else {
    minEl.value = min.toFixed(2);
    maxEl.value = max.toFixed(2);
  }
  return { min, max, title };
}

function refreshSeries(): void {
  series.pressure = pp.history_series("pressure") as Float32Array;
  series.crown = pp.history_series("crown") as Float32Array;
  series.skirt = pp.history_series("skirt") as Float32Array;
  series.bearing = pp.history_series("bearing") as Float32Array;
  series.side = pp.history_series("side") as Float32Array;
  series.crank = pp.history_series("crank") as Float32Array;
  series.eta = [];
  for (let k = 1; k <= pp.mode_count(); k++) {
    series.eta.push(pp.history_series(`eta${k}`) as Float32Array);
  }
  const scrub = $<HTMLInputElement>("scrubber");
  scrub.max = String(Math.max(0, pp.frame_count() - 1));
  const modeSel = $<HTMLSelectElement>("mode-select");
  modeSel.innerHTML = "";
  for (let i = 0; i < pp.mode_count(); i++) {
    const opt = document.createElement("option");
    opt.value = String(i);
    opt.textContent = `${i + 1}. ${pp.mode_name(i)}`;
    modeSel.appendChild(opt);
  }
  updateModeFreq();
  fillStats();
}

function fillStats(): void {
  const stats = $("stats");
  stats.innerHTML = `
    <dt>Dataset</dt><dd>${pp.name()}</dd>
    <dt>Nodes</dt><dd>${pp.node_count()}</dd>
    <dt>Hex elements</dt><dd>${pp.element_count()}</dd>
    <dt>Modes</dt><dd>${pp.mode_count()}</dd>
    <dt>Frames</dt><dd>${pp.frame_count()}</dd>
    <dt>Peak |u|</dt><dd>${pp.peak_disp_um().toFixed(2)} µm</dd>
    <dt>Peak VM</dt><dd>${pp.peak_vm_mpa().toFixed(1)} MPa</dd>
    <dt>Bore × stroke</dt><dd>${pp.bore_mm()} × ${pp.stroke_mm()} mm</dd>
    <dt>Speed</dt><dd>${pp.rpm()} rpm</dd>
  `;
}

function updateModeFreq(): void {
  const mode = Number($<HTMLSelectElement>("mode-select").value || 0);
  const hz = pp.mode_frequency_hz(mode);
  $("mode-freq").textContent = `${(hz / 1000).toFixed(2)} kHz`;
}

function bindTopology(): void {
  viewer.setTopology(pp.triangles(), pp.edges(), pp.rest_positions());
}

function eigenRange(): { min: number; max: number; title: string } {
  const values = currentValues();
  let min = Infinity;
  let max = -Infinity;
  for (let i = 0; i < values.length; i++) {
    min = Math.min(min, values[i]);
    max = Math.max(max, values[i]);
  }
  if (!Number.isFinite(min) || !Number.isFinite(max) || max - min < 1e-6) {
    min = 0;
    max = 1;
  }
  return { min, max, title: "Mode |u| (µm)" };
}

function currentPositions(): Float32Array {
  if (view === "eigen") {
    const mode = Number($<HTMLSelectElement>("mode-select").value || 0);
    return pp.eigen_positions(mode, Math.max(deform, 1) * 0.012, eigenPhase);
  }
  return pp.positions(frame, deform);
}

function currentValues(): Float32Array {
  if (view === "eigen") {
    const mode = Number($<HTMLSelectElement>("mode-select").value || 0);
    return pp.eigen_magnitude(mode, eigenPhase);
  }
  return pp.field_values(frame, field);
}

function renderFrame(): void {
  const range = view === "eigen" ? eigenRange() : fieldRange();
  const clipAxis = $<HTMLSelectElement>("clip-axis").value as "off" | "x" | "y" | "z";
  const clipT = Number($<HTMLInputElement>("clip-slider").value) / 1000;
  viewer.update({
    mode: view,
    positions: currentPositions(),
    rest: pp.rest_positions(),
    values: currentValues(),
    vmin: range.min,
    vmax: range.max,
    cmap,
    showEdges: $<HTMLInputElement>("tog-edges").checked,
    showGhost: $<HTMLInputElement>("tog-ghost").checked,
    clipAxis,
    clipT,
    pinY: pp.piston_pin_y(frame),
    crankX: pp.crank_pin_x(frame),
    crankY: pp.crank_pin_y(frame),
    crankAngleDeg: pp.crank_angle(frame),
  });

  paintColorbar($<HTMLCanvasElement>("colorbar-canvas"), cmap);
  $("cb-min").textContent = range.min.toFixed(2);
  $("cb-max").textContent = range.max.toFixed(2);
  $("cb-mid").textContent = ((range.min + range.max) * 0.5).toFixed(2);
  $("cb-title").textContent = range.title;

  const ca = pp.crank_angle(frame);
  $("readout").textContent = `${ca.toFixed(1)}°  ·  frame ${frame}`;
  const mode = Number($<HTMLSelectElement>("mode-select").value || 0);
  const modeLine =
    view === "eigen"
      ? `${pp.mode_name(mode)} · ${(pp.mode_frequency_hz(mode) / 1000).toFixed(2)} kHz<br/>`
      : "";
  $("hud").innerHTML = `
    ${view === "assembly" ? "Engine assembly" : view === "floating" ? "Piston floating frame" : "Eigenmode inspector"}<br/>
    ${modeLine}
    Crank ${ca.toFixed(1)}° · p = ${pp.gas_pressure(frame).toFixed(3)} MPa<br/>
    Crown ${pp.peak_crown(frame).toFixed(2)} µm · Skirt ${pp.peak_skirt(frame).toFixed(2)} µm<br/>
    Scale ${deform.toFixed(0)}×
  `;
  $<HTMLInputElement>("scrubber").value = String(frame);

  const crankMax = series.crank.length ? series.crank[series.crank.length - 1] : 1440;
  drawChart($<HTMLCanvasElement>("chart-pressure"), [
    { label: "p", color: "#3ec6c0", values: series.pressure },
  ], frame, `crank angle 0–${crankMax.toFixed(0)}°`);
  drawChart($<HTMLCanvasElement>("chart-deform"), [
    { label: "crown", color: "#f0b429", values: series.crown },
    { label: "skirt", color: "#ff7a59", values: series.skirt },
    ...series.eta.map((values, i) => ({
      label: `η${i + 1}`,
      color: ["#7aa2ff", "#c084fc", "#34d399", "#f472b6"][i % 4],
      values,
    })),
  ], frame, "crank angle");
  drawChart($<HTMLCanvasElement>("chart-force"), [
    { label: "bearing", color: "#93c5fd", values: series.bearing },
    { label: "side", color: "#fb7185", values: series.side },
  ], frame, "crank angle");
}

function reloadDemo(): void {
  loading.classList.remove("hidden");
  loading.textContent = "Building demo cycle fields…";
  requestAnimationFrame(() => {
    pp.load_demo();
    frame = 12;
    framePos = 12;
    bindTopology();
    refreshSeries();
    renderFrame();
    loading.classList.add("hidden");
    setStatus(`${pp.name()} · ${pp.element_count()} hexes · ${pp.mode_count()} modes`);
  });
}

async function onFile(file: File): Promise<void> {
  const text = await file.text();
  const name = file.name.toLowerCase();
  loading.classList.remove("hidden");
  loading.textContent = `Loading ${file.name}…`;
  try {
    if (name.endsWith(".json")) pp.load_json(text);
    else if (name.endsWith(".vtk")) pp.load_vtk(text);
    else if (name.endsWith(".csv")) pp.load_csv(text);
    else throw new Error("Use a .json, .vtk, or .csv file");
    frame = 0;
    framePos = 0;
    bindTopology();
    refreshSeries();
    renderFrame();
    setStatus(`Loaded ${file.name}`);
  } catch (err) {
    setStatus(String(err));
    console.error(err);
  } finally {
    loading.classList.add("hidden");
  }
}

function wireUi(): void {
  $("btn-demo").addEventListener("click", () => reloadDemo());
  $("demo-select").addEventListener("change", () => reloadDemo());
  $<HTMLInputElement>("file-input").addEventListener("change", (ev) => {
    const file = (ev.target as HTMLInputElement).files?.[0];
    if (file) void onFile(file);
  });
  $("btn-vtk").addEventListener("click", () => {
    download(`piston-post-frame-${frame}.vtk`, pp.export_vtk(frame, deform), "text/plain");
  });
  $("btn-csv").addEventListener("click", () => {
    download("piston-post-history.csv", pp.export_csv(), "text/csv");
  });
  const shot = () => downloadDataUrl(`piston-post-${frame}.png`, viewer.screenshot());
  $("btn-png").addEventListener("click", shot);
  $("btn-shot").addEventListener("click", shot);

  $("view-modes").addEventListener("click", (ev) => {
    const btn = (ev.target as HTMLElement).closest("button");
    if (!btn) return;
    view = btn.dataset.view as ViewMode;
    for (const b of Array.from($("view-modes").querySelectorAll("button"))) b.classList.remove("active");
    btn.classList.add("active");
    viewer.frameMode(view);
    renderFrame();
  });
  $("field-select").addEventListener("change", (ev) => {
    field = (ev.target as HTMLSelectElement).value;
    renderFrame();
  });
  $("cmap-select").addEventListener("change", (ev) => {
    cmap = (ev.target as HTMLSelectElement).value as ColormapName;
    renderFrame();
  });
  document.querySelectorAll('input[name="scale-mode"]').forEach((el) => {
    el.addEventListener("change", () => renderFrame());
  });
  $("scale-min").addEventListener("change", () => renderFrame());
  $("scale-max").addEventListener("change", () => renderFrame());
  $("deform-scale").addEventListener("input", (ev) => {
    deform = Number((ev.target as HTMLInputElement).value);
    $("deform-label").textContent = `${deform.toFixed(0)}×`;
    renderFrame();
  });
  $("tog-ghost").addEventListener("change", () => renderFrame());
  $("tog-edges").addEventListener("change", () => renderFrame());
  $("clip-axis").addEventListener("change", () => renderFrame());
  $("clip-slider").addEventListener("input", () => renderFrame());
  $("mode-select").addEventListener("change", () => {
    updateModeFreq();
    renderFrame();
  });
  document.querySelector(".presets")?.addEventListener("click", (ev) => {
    const btn = (ev.target as HTMLElement).closest("button");
    if (btn?.dataset.preset) viewer.setPreset(btn.dataset.preset);
  });

  $("btn-play").addEventListener("click", () => {
    playing = !playing;
    $("btn-play").textContent = playing ? "Pause" : "Play";
  });
  $("btn-prev").addEventListener("click", () => {
    playing = false;
    $("btn-play").textContent = "Play";
    frame = (frame - 1 + pp.frame_count()) % pp.frame_count();
    framePos = frame;
    renderFrame();
  });
  $("btn-next").addEventListener("click", () => {
    playing = false;
    $("btn-play").textContent = "Play";
    frame = (frame + 1) % pp.frame_count();
    framePos = frame;
    renderFrame();
  });
  $("speed-select").addEventListener("change", (ev) => {
    speed = Number((ev.target as HTMLSelectElement).value);
  });
  $("scrubber").addEventListener("input", (ev) => {
    playing = false;
    $("btn-play").textContent = "Play";
    frame = Number((ev.target as HTMLInputElement).value);
    framePos = frame;
    renderFrame();
  });
  $("btn-charts").addEventListener("click", () => {
    chartsCollapsed = !chartsCollapsed;
    $("charts-panel").classList.toggle("collapsed", chartsCollapsed);
    document.querySelector(".workspace")?.classList.toggle("charts-collapsed", chartsCollapsed);
    $("btn-charts").textContent = chartsCollapsed ? "Expand" : "Collapse";
    viewer.resize();
  });
  window.addEventListener("resize", () => {
    viewer.resize();
    renderFrame();
  });
}

function tick(ts: number): void {
  const dt = lastTs ? (ts - lastTs) / 1000 : 0;
  lastTs = ts;
  if (playing && pp) {
    if (view === "eigen") {
      const mode = Number($<HTMLSelectElement>("mode-select").value || 0);
      const hz = Math.max(pp.mode_frequency_hz(mode), 1);
      // Slow the kilohertz mode to a visible oscillation while keeping relative rates.
      eigenPhase += dt * speed * (hz / 3400) * Math.PI * 2 * 0.7;
      renderFrame();
    } else {
      // 1× advances 90 crank degrees per second so the fired cycle is readable.
      const framesPerSec = 90 * speed;
      const total = Math.max(pp.frame_count(), 1);
      framePos = (framePos + Math.min(dt, 0.1) * framesPerSec) % total;
      const nextFrame = Math.floor(framePos) % total;
      if (nextFrame !== frame) {
        frame = nextFrame;
        renderFrame();
      }
    }
  }
  viewer.render();
  requestAnimationFrame(tick);
}

async function boot(): Promise<void> {
  wireUi();
  await init();
  pp = new PostProcessor();
  bindTopology();
  refreshSeries();
  frame = 12;
  framePos = 12;
  renderFrame();
  loading.classList.add("hidden");
  setStatus(`${pp.name()} · ${pp.element_count()} hexes · peak ${pp.peak_disp_um().toFixed(1)} µm`);
  viewer.frameMode("assembly");
  requestAnimationFrame(tick);
}

boot().catch((err) => {
  loading.textContent = String(err);
  console.error(err);
});
