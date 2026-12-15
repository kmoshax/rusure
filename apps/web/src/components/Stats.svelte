<script lang="ts">
  import Card from "./ui/Card.svelte";
  import { session } from "../lib/session.svelte";
  import { formatClock } from "../lib/format";
  import { styleName } from "../lib/styles";
  import type { Point } from "../lib/types";

  const MM_PER_CM = 10;
  const MIN_SHOWN_SAVING = 0.005;

  const strokeLength = (stroke: Point[]) => stroke.slice(1).reduce((sum, p, i) => sum + Math.hypot(p[0] - stroke[i][0], p[1] - stroke[i][1]), 0);

  const stats = $derived.by(() => {
    const drawing = session.drawing;
    if (!drawing) return null;
    const inkLength = drawing.strokes.reduce((sum, stroke) => sum + strokeLength(stroke), 0);
    const longest = Math.max(drawing.tFast, drawing.tNaive);
    const saving = 1 - drawing.tFast / drawing.tNaive;
    return {
      style: styleName(drawing.mode),
      strokes: drawing.lens.length.toLocaleString(),
      ink: (inkLength / MM_PER_CM).toFixed(0) + " cm",
      processing: (drawing.ms / 1000).toFixed(1) + " s",
      fast: formatClock(drawing.tFast),
      naive: formatClock(drawing.tNaive),
      fastShare: (100 * drawing.tFast) / longest,
      naiveShare: (100 * drawing.tNaive) / longest,
      saving: saving > MIN_SHOWN_SAVING ? `${Math.round(saving * 100)}% faster` : "",
    };
  });
</script>

<Card title="Stats">
  <div class="stats">
    <div class="stat"><span>Style</span><b>{stats?.style ?? "—"}</b></div>
    <div class="stat"><span>Strokes</span><b>{stats?.strokes ?? "—"}</b></div>
    <div class="stat"><span>Ink length</span><b>{stats?.ink ?? "—"}</b></div>
    <div class="stat"><span>Processing</span><b>{stats?.processing ?? "—"}</b></div>
  </div>
  <div class="compare">
    <div class="hd"><span>Drawing time</span>{#if stats?.saving}<span class="save">{stats.saving}</span>{/if}</div>
    <div class="bar fast"><span>Smart planner</span><div class="tr"><i style:width="{stats?.fastShare ?? 0}%"></i></div><b>{stats?.fast ?? "—"}</b></div>
    <div class="bar"><span>Constant speed</span><div class="tr"><i style:width="{stats?.naiveShare ?? 0}%"></i></div><b>{stats?.naive ?? "—"}</b></div>
  </div>
</Card>

<style>
  .stats { display:grid; grid-template-columns:1fr 1fr; gap:8px; }
  .stat { background:var(--surface-2); border:1px solid var(--line); border-radius:var(--r); padding:10px 12px; }
  .stat span { display:block; font-size:11.5px; color:var(--muted); font-weight:500; }
  .stat b { display:block; font-size:18px; font-weight:650; margin-top:2px; letter-spacing:-.3px; font-variant-numeric:tabular-nums; }
  .compare { display:flex; flex-direction:column; gap:8px; }
  .hd { display:flex; justify-content:space-between; align-items:baseline; }
  .hd span { font-size:12px; color:var(--muted); font-weight:500; }
  .hd .save { font-size:12px; font-weight:600; color:var(--ok); background:var(--ok-soft); padding:2px 8px; border-radius:999px; }
  .bar { display:grid; grid-template-columns:96px 1fr 44px; align-items:center; gap:8px; font-size:12px; color:var(--text-2); }
  .tr { height:8px; background:var(--sunken); border-radius:4px; overflow:hidden; }
  .tr i { display:block; height:100%; width:0; border-radius:4px; background:var(--dim); transition:width .5s ease; }
  .fast .tr i { background:var(--accent); }
  .bar b { font:500 12px var(--mono); text-align:right; color:var(--text); }
</style>
