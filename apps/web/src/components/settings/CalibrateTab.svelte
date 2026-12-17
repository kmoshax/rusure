<script lang="ts">
  import { session } from "../../lib/session.svelte";
  import { playback } from "../../lib/playback.svelte";
  import { toast } from "../../lib/toasts.svelte";
  import { ROBOT_URL, postStrokes, robotCommand, robotMove } from "../../lib/robot";
  import { PAGE_H, PAGE_W, fk, pageToRobot } from "../../lib/geometry";
  import { shape } from "../../lib/shape.svelte";
  import type { Point } from "../../lib/types";

  /** Robot moves are sent at most this often while dragging; the 3D robot follows every mouse move. */
  const SEND_EVERY_MS = 150;
  const TEST_MARGIN_MM = 6;
  const TEST_SQUARE: Point[][] = [[[TEST_MARGIN_MM, TEST_MARGIN_MM], [PAGE_W - TEST_MARGIN_MM, TEST_MARGIN_MM], [PAGE_W - TEST_MARGIN_MM, PAGE_H - TEST_MARGIN_MM], [TEST_MARGIN_MM, PAGE_H - TEST_MARGIN_MM], [TEST_MARGIN_MM, TEST_MARGIN_MM]]];
  const HOME: Point = [0, PAGE_H / 2];

  let pen = $state<Point>([...HOME]);
  let down = $state(false);
  let speed = $state(15);
  let dragging = $state(false);
  let pad = $state<HTMLDivElement>();
  let lastSent = 0, pending: ReturnType<typeof setTimeout> | undefined;

  /** Real robot first if it is there; the 3D robot always moves, so this works on stage without the robot. */
  async function onRobot(action: () => Promise<unknown>) {
    if (!session.robotOnline) return;
    try { await action(); } catch (error) { toast("Robot: " + (error as Error).message, true); }
  }

  function show3d(at: Point, penDown: boolean) {
    const g = shape.current;
    playback.moveBy(g, ...pageToRobot(g, at[0], at[1]), penDown);
  }

  function sendGoto() {
    clearTimeout(pending);
    const [u, v] = pen;
    lastSent = performance.now();
    onRobot(() => robotMove("goto", { u: u.toFixed(1), v: v.toFixed(1) }));
  }

  function goTo(at: Point) {
    pen = at;
    show3d(at, down);
    const wait = SEND_EVERY_MS - (performance.now() - lastSent);
    clearTimeout(pending);
    if (wait <= 0) sendGoto(); else pending = setTimeout(sendGoto, wait);
  }

  function padPoint(e: PointerEvent): Point {
    const rect = pad!.getBoundingClientRect();
    const clamp = (x: number) => Math.max(0, Math.min(1, x));
    return [clamp((e.clientX - rect.left) / rect.width) * PAGE_W, clamp((e.clientY - rect.top) / rect.height) * PAGE_H];
  }

  function setPen(penDown: boolean) {
    down = penDown;
    show3d(pen, penDown);
    onRobot(() => robotMove("pen", { v: penDown ? 1 : 0 }));
  }

  function home() {
    setPen(false);
    goTo([...HOME]);
  }

  /** Both arms straight out to the sides: the pose to fit the servo horns in (like MatixYo's "Assembly"). */
  function assembly() {
    down = false;
    const g = shape.current;
    playback.moveBy(g, ...fk(g, 90, 90), false);
    onRobot(async () => {
      await robotMove("set", { s: 0, v: 90 });
      await robotCommand("set", { s: 1, v: 90 });
    });
  }

  async function testSquare() {
    try {
      await postStrokes(TEST_SQUARE);
      toast("The robot is drawing a test square");
    } catch (error) {
      toast("Robot: " + (error as Error).message, true);
    }
  }

  function changeSpeed() {
    onRobot(() => robotCommand("speed", { v: speed }));
  }

  $effect(() => {
    if (!session.robotOnline) return;
    robotCommand("state").then((state) => (speed = state.speed)).catch(() => {});
  });
</script>

<div class="cal">
  <div class="surface">
    <div class="pad" bind:this={pad} role="application" aria-label="Click to move the pen"
         onpointerdown={(e) => { dragging = true; pad!.setPointerCapture(e.pointerId); goTo(padPoint(e)); }}
         onpointermove={(e) => dragging && goTo(padPoint(e))}
         onpointerup={() => { dragging = false; sendGoto(); }}>
      <span class="edge">robot side</span>
      <span class="cross" style:left="{(pen[0] / PAGE_W) * 100}%" style:top="{(pen[1] / PAGE_H) * 100}%" class:down></span>
    </div>
    <div class="readout"><span>Click or drag on the page to move the pen</span><span class="mono">{pen[0].toFixed(1)}, {pen[1].toFixed(1)} mm</span></div>
  </div>

  <div class="side">
    <section>
      <h4>Pen</h4>
      <div class="pair">
        <button class="btn" class:on={!down} onclick={() => setPen(false)}>Up</button>
        <button class="btn" class:on={down} onclick={() => setPen(true)}>Down</button>
      </div>
    </section>

    <section>
      <h4>Move</h4>
      <div class="pair">
        <button class="btn" onclick={home} title="Pen up, then to the near edge of the page">Home</button>
        <button class="btn" onclick={assembly} title="Both arms straight out to the sides, to fit the servo horns">Assembly pose</button>
      </div>
    </section>

    <section>
      <h4>Drawing speed <span class="mono">{speed} mm/s</span></h4>
      <input type="range" min="3" max="40" step="1" bind:value={speed} onchange={changeSpeed} disabled={!session.robotOnline} />
    </section>

    <section>
      <h4>Robot</h4>
      <div class="pair">
        <button class="btn" disabled={!session.robotOnline} onclick={testSquare}>Test square</button>
        <button class="btn danger" disabled={!session.robotOnline} onclick={() => onRobot(() => robotCommand("stop"))}>Stop</button>
      </div>
      <button class="btn block" disabled={!session.robotOnline} onclick={() => onRobot(() => robotCommand("enable", { v: 0 }))}>Relax servos</button>
    </section>

    <a class="fine" href={ROBOT_URL} target="_blank" rel="noreferrer">Servo trim and pen height: open the robot's own page ↗</a>
  </div>
</div>

<style>
  .cal { display:grid; grid-template-columns:minmax(0,1fr) 220px; gap:18px; }
  .surface { background:var(--sunken); border-radius:var(--r); padding:14px 14px 14px 26px; display:flex; flex-direction:column; gap:8px; align-items:center; }
  .pad { position:relative; width:min(100%, 320px); aspect-ratio:74 / 90; background:#fff; border-radius:6px; box-shadow:0 0 0 1px var(--line); cursor:crosshair; touch-action:none;
         background-image:linear-gradient(rgba(0,0,0,.05) 1px, transparent 1px), linear-gradient(90deg, rgba(0,0,0,.05) 1px, transparent 1px); background-size:10% 10%; }
  .edge { position:absolute; left:-9px; top:50%; transform:translate(-50%, -50%) rotate(-90deg); font-size:10px; letter-spacing:.06em; text-transform:uppercase; color:var(--dim); pointer-events:none; white-space:nowrap; }
  .cross { position:absolute; width:22px; height:22px; margin:-11px 0 0 -11px; border-radius:50%; border:2px solid #151515; background:rgba(255,184,0,.25); pointer-events:none; transition:left .08s, top .08s; }
  .cross::after { content:""; position:absolute; inset:7px; border-radius:50%; background:#151515; }
  .cross.down { background:#FFB800; }
  .readout { width:min(100%, 320px); display:flex; justify-content:space-between; font-size:11.5px; color:var(--muted); gap:8px; }
  .side { display:flex; flex-direction:column; gap:14px; }
  section { display:flex; flex-direction:column; gap:7px; }
  h4 { margin:0; font-size:12px; font-weight:600; color:var(--text-2); display:flex; justify-content:space-between; }
  h4 .mono { font-weight:500; color:var(--muted); }
  .pair { display:grid; grid-template-columns:1fr 1fr; gap:6px; }
  .btn.on, .btn.on:hover:not(:disabled) { background:var(--accent); border-color:var(--accent); color:var(--accent-ink); }
  .btn.danger:not(:disabled) { color:#b3392d; border-color:#e8b4ae; }
  input[type=range] { width:100%; accent-color:#151515; margin:0; }
  .fine { font-size:12px; color:var(--text-2); margin-top:auto; text-decoration:none; border-top:1px solid var(--line); padding-top:10px; }
  .fine:hover { color:var(--text); text-decoration:underline; }
  @media (max-width: 760px) { .cal { grid-template-columns:1fr; } }
</style>
