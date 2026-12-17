<script lang="ts">
  import { session } from "../../lib/session.svelte";
  import { playback } from "../../lib/playback.svelte";
  import { redrawWithStyle } from "../../lib/app";
  import { toast } from "../../lib/toasts.svelte";
  import { geometryOf, robotCommand, saveGeometry } from "../../lib/robot";
  import { DEFAULT_GEOMETRY, LIMITS, PAGE_H, PAGE_W, elbows, ik, pageToRobot, reachable, type Geometry } from "../../lib/geometry";
  import { shape } from "../../lib/shape.svelte";

  type Field = { key: keyof Geometry; label: string; hint: string; unit: string; step: number; scale?: number };
  const FIELDS: Field[] = [
    { key: "l2", label: "Arm", hint: "servo shaft to elbow", unit: "mm", step: 0.5 },
    { key: "l3", label: "Forearm", hint: "elbow to pen", unit: "mm", step: 0.5 },
    { key: "l1", label: "Servo spacing", hint: "between the two servo shafts", unit: "mm", step: 0.1 },
    { key: "y0", label: "Drawing distance", hint: "servos to the near edge of the drawing", unit: "mm", step: 1 },
    { key: "k", label: "Drawing size", hint: "of the full 74 × 90 mm page", unit: "%", step: 1, scale: 100 },
  ];
  const KEYS = FIELDS.map((f) => f.key);
  /** Body of the robot in the top view (robot frame, mm): the servo box. */
  const BOX = { x: -21, y: -30, w: 42, h: 42.8 };

  let draft = $state<Geometry>({ ...shape.current });
  let hover = $state<[number, number] | null>(null);
  let saving = $state(false);
  let svg = $state<SVGSVGElement>();

  const fits = $derived(reachable(draft));
  const changed = $derived(KEYS.some((key) => draft[key] !== shape.current[key]));
  const pen = $derived(hover ?? pageToRobot(draft, PAGE_W / 2, PAGE_H / 2));
  const angles = $derived(ik(draft, pen[0], pen[1]));
  const joints = $derived(angles ? elbows(draft, angles[0], angles[1]) : null);
  const page = $derived.by(() => {
    const [x0, y0] = pageToRobot(draft, 0, 0), [x1, y1] = pageToRobot(draft, PAGE_W, PAGE_H);
    return { x: Math.min(x0, x1), y: Math.min(y0, y1), w: Math.abs(x1 - x0), h: Math.abs(y1 - y0) };
  });
  /** Fits the body, the elbows' widest swing and the drawing, as a square so the picture keeps its shape. */
  const view = $derived.by(() => {
    const pad = 10;
    const half = Math.max(draft.l1 / 2 + draft.l2, page.w / 2) + pad;
    const top = BOX.y - pad, bottom = page.y + page.h + pad;
    const size = Math.max(2 * half, bottom - top);
    return { x: -size / 2, y: top - (size - (bottom - top)) / 2, w: size, h: size };
  });

  const shown = (f: Field) => +(draft[f.key] * (f.scale ?? 1)).toFixed(f.step < 1 ? 1 : 0);
  function edit(f: Field, raw: number) {
    if (!Number.isFinite(raw)) return;
    draft[f.key] = raw / (f.scale ?? 1);
  }

  function track(e: PointerEvent) {
    const matrix = svg?.getScreenCTM();
    if (!svg || !matrix) return;
    const point = new DOMPoint(e.clientX, e.clientY).matrixTransform(matrix.inverse());
    hover = [point.x, point.y];
  }

  async function apply() {
    const next = $state.snapshot(draft) as Geometry;
    shape.set(next);
    playback.showGeometry(next);
    redrawWithStyle();
    if (!session.robotOnline) { toast("Applied to the simulation"); return; }
    saving = true;
    try {
      await saveGeometry(next);
      toast("Saved on the robot and in the simulation");
    } catch (error) {
      toast("The robot did not take it: " + (error as Error).message, true);
    } finally {
      saving = false;
    }
  }

  async function loadFromRobot() {
    try {
      draft = geometryOf(await robotCommand("state"), draft);
      toast("Loaded the robot's numbers");
    } catch (error) {
      toast("Could not read the robot: " + (error as Error).message, true);
    }
  }
</script>

<div class="shape">
  <figure class:bad={!fits}>
    <svg bind:this={svg} viewBox="{view.x} {view.y} {view.w} {view.h}" role="img" aria-label="Top view of the robot arms"
         onpointermove={track} onpointerleave={() => (hover = null)}>
      <defs>
        <pattern id="grid" width="10" height="10" patternUnits="userSpaceOnUse"><path d="M10 0H0V10" fill="none" class="gridline" /></pattern>
      </defs>
      <rect x={view.x} y={view.y} width={view.w} height={view.h} fill="url(#grid)" />
      <rect class="box" x={BOX.x} y={BOX.y} width={BOX.w} height={BOX.h} rx="3" />
      <rect class="page" x={page.x} y={page.y} width={page.w} height={page.h} rx="1.5" />
      <text class="page-label" x={page.x + page.w / 2} y={page.y + page.h + 6}>{(PAGE_W * draft.k).toFixed(0)} × {(PAGE_H * draft.k).toFixed(0)} mm</text>
      {#if joints && angles}
        {@const servoL = [draft.l1 / 2, 0]}
        {@const servoR = [-draft.l1 / 2, 0]}
        <line class="arm" x1={servoL[0]} y1={servoL[1]} x2={joints[0][0]} y2={joints[0][1]} />
        <line class="arm" x1={servoR[0]} y1={servoR[1]} x2={joints[1][0]} y2={joints[1][1]} />
        <line class="fore" x1={joints[0][0]} y1={joints[0][1]} x2={pen[0]} y2={pen[1]} />
        <line class="fore" x1={joints[1][0]} y1={joints[1][1]} x2={pen[0]} y2={pen[1]} />
        <circle class="servo" cx={servoL[0]} cy={servoL[1]} r="3.4" /><circle class="servo" cx={servoR[0]} cy={servoR[1]} r="3.4" />
        <circle class="joint" cx={joints[0][0]} cy={joints[0][1]} r="2.2" /><circle class="joint" cx={joints[1][0]} cy={joints[1][1]} r="2.2" />
        <circle class="pen" cx={pen[0]} cy={pen[1]} r="2.6" />
      {:else}
        <circle class="servo" cx={draft.l1 / 2} cy="0" r="3.4" /><circle class="servo" cx={-draft.l1 / 2} cy="0" r="3.4" />
        <g class="miss" transform="translate({pen[0]} {pen[1]})"><path d="M-3 -3L3 3M3 -3L-3 3" /></g>
      {/if}
    </svg>
    <figcaption>
      {#if angles}<span class="mono">{angles[0].toFixed(0)}° / {angles[1].toFixed(0)}°</span>{:else}<span>Out of reach</span>{/if}
      <span class="tip">Move the mouse over the picture to try a point</span>
    </figcaption>
  </figure>

  <div class="fields">
    {#each FIELDS as f (f.key)}
      {@const [min, max] = LIMITS[f.key]}
      <label class="field">
        <span class="name">{f.label}<small>{f.hint}</small></span>
        <span class="value"><input type="number" step={f.step} min={min * (f.scale ?? 1)} max={max * (f.scale ?? 1)} value={shown(f)} oninput={(e) => edit(f, e.currentTarget.valueAsNumber)} /><em>{f.unit}</em></span>
        <input class="slider" type="range" step={f.step} min={min * (f.scale ?? 1)} max={max * (f.scale ?? 1)} value={shown(f)} oninput={(e) => edit(f, e.currentTarget.valueAsNumber)} />
      </label>
    {/each}

    <p class="reach" class:bad={!fits}>
      {#if fits}<b>✓</b> The arms reach every point of the drawing.{:else}<b>!</b> The arms cannot reach all of the drawing. Make it smaller, move it, or use longer arms.{/if}
    </p>

    <div class="actions">
      <button class="btn" onclick={() => (draft = { ...DEFAULT_GEOMETRY })}>Defaults</button>
      {#if session.robotOnline}<button class="btn" onclick={loadFromRobot}>Read from robot</button>{/if}
      <button class="btn primary" disabled={!fits || !changed || saving} onclick={apply}>{saving ? "Saving…" : session.robotOnline ? "Apply & save to robot" : "Apply"}</button>
    </div>
  </div>
</div>

<style>
  .shape { display:grid; grid-template-columns:minmax(0,1.1fr) minmax(0,1fr); gap:20px; }
  figure { margin:0; background:var(--sunken); border-radius:var(--r); padding:10px; display:flex; flex-direction:column; gap:8px; }
  svg { width:100%; aspect-ratio:1 / 1; display:block; cursor:crosshair; touch-action:none; }
  .gridline { stroke:rgba(0,0,0,.05); stroke-width:.3; }
  .box { fill:#e6e3dc; stroke:#cfcac0; stroke-width:.6; }
  .page { fill:#fff; stroke:#3aa35b; stroke-width:.8; }
  .bad .page { stroke:#d9483b; stroke-dasharray:2 1.5; }
  .page-label { font-size:4px; fill:var(--muted); text-anchor:middle; dominant-baseline:hanging; font-family:var(--mono); }
  .arm { stroke:#151515; stroke-width:3.2; stroke-linecap:round; }
  .fore { stroke:#FFB800; stroke-width:2.4; stroke-linecap:round; }
  .servo { fill:#151515; }
  .joint { fill:#fff; stroke:#151515; stroke-width:.9; }
  .pen { fill:#151515; stroke:#FFB800; stroke-width:1.2; }
  .miss path { stroke:#d9483b; stroke-width:1.2; stroke-linecap:round; }
  figcaption { display:flex; justify-content:space-between; gap:8px; font-size:11.5px; color:var(--muted); padding:0 4px; }
  .tip { color:var(--dim); }

  .fields { display:flex; flex-direction:column; gap:12px; }
  .field { display:grid; grid-template-columns:1fr auto; gap:6px 10px; align-items:center; }
  .name { font-size:13px; font-weight:600; display:flex; flex-direction:column; }
  .name small { font-weight:400; color:var(--muted); font-size:11.5px; }
  .value { display:flex; align-items:center; gap:4px; }
  .value input { width:72px; height:32px; text-align:right; font-family:var(--mono); font-size:13px; background:var(--surface); color:var(--text); border:1px solid var(--line-2); border-radius:var(--r-sm); padding:0 8px; }
  .value em { font-style:normal; color:var(--muted); font-size:12px; width:22px; }
  .slider { grid-column:1 / -1; width:100%; accent-color:#151515; margin:0; }
  .reach { margin:2px 0 0; font-size:12.5px; padding:9px 11px; border-radius:var(--r-sm); background:var(--ok-soft); color:var(--ok); }
  .reach.bad { background:#fbe9e7; color:#b3392d; }
  .reach b { margin-right:4px; }
  .actions { display:flex; gap:8px; justify-content:flex-end; flex-wrap:wrap; margin-top:auto; }
  @media (max-width: 760px) { .shape { grid-template-columns:1fr; } }
</style>
