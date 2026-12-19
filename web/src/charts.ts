export interface Series {
  label: string;
  color: string;
  values: Float32Array;
}

export function drawChart(
  canvas: HTMLCanvasElement,
  series: Series[],
  frame: number,
  xLabel: string,
): void {
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const cssW = canvas.clientWidth || 300;
  const cssH = canvas.clientHeight || 110;
  canvas.width = Math.floor(cssW * dpr);
  canvas.height = Math.floor(cssH * dpr);
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, cssW, cssH);
  ctx.fillStyle = "#0e141c";
  ctx.fillRect(0, 0, cssW, cssH);

  const pad = { l: 42, r: 8, t: 8, b: 18 };
  const w = cssW - pad.l - pad.r;
  const h = cssH - pad.t - pad.b;
  const n = Math.max(1, ...series.map((s) => s.values.length));

  let ymin = Infinity;
  let ymax = -Infinity;
  for (const s of series) {
    for (let i = 0; i < s.values.length; i++) {
      ymin = Math.min(ymin, s.values[i]);
      ymax = Math.max(ymax, s.values[i]);
    }
  }
  if (!Number.isFinite(ymin) || !Number.isFinite(ymax)) {
    ymin = 0;
    ymax = 1;
  }
  if (Math.abs(ymax - ymin) < 1e-9) {
    ymax = ymin + 1;
  }
  const ypad = 0.08 * (ymax - ymin);
  ymin -= ypad;
  ymax += ypad;
  if (ymin < 0 && series.every((s) => {
    for (let i = 0; i < s.values.length; i++) if (s.values[i] < 0) return false;
    return true;
  })) {
    ymin = 0;
  }

  ctx.strokeStyle = "#243140";
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let g = 0; g <= 4; g++) {
    const y = pad.t + (h * g) / 4;
    ctx.moveTo(pad.l, y);
    ctx.lineTo(pad.l + w, y);
  }
  ctx.stroke();

  ctx.fillStyle = "#8ea0b5";
  ctx.font = "10px sans-serif";
  ctx.textAlign = "right";
  ctx.fillText(ymax.toFixed(2), pad.l - 4, pad.t + 8);
  ctx.fillText(ymin.toFixed(2), pad.l - 4, pad.t + h);
  ctx.textAlign = "center";
  ctx.fillText(xLabel, pad.l + w / 2, cssH - 4);

  for (const s of series) {
    if (s.values.length < 2) continue;
    ctx.strokeStyle = s.color;
    ctx.lineWidth = 1.4;
    ctx.beginPath();
    for (let i = 0; i < s.values.length; i++) {
      const x = pad.l + (w * i) / (s.values.length - 1);
      const y = pad.t + h * (1 - (s.values[i] - ymin) / (ymax - ymin));
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();
  }

  const cursor = Math.min(Math.max(frame, 0), n - 1);
  const cx = pad.l + (w * cursor) / Math.max(1, n - 1);
  ctx.strokeStyle = "#f0b429";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(cx, pad.t);
  ctx.lineTo(cx, pad.t + h);
  ctx.stroke();

  let lx = pad.l + 4;
  ctx.textAlign = "left";
  for (const s of series) {
    ctx.fillStyle = s.color;
    ctx.fillText(s.label, lx, pad.t + 10);
    lx += ctx.measureText(s.label).width + 10;
  }
}
