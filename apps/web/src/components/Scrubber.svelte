<script lang="ts">
  import { playback } from "../lib/playback.svelte";
  import { session } from "../lib/session.svelte";

  let bar: HTMLDivElement;
  let scrubbing = $state(false);
  let wasPlaying = false;

  const percent = $derived(playback.totalTime ? (100 * Math.min(playback.time, playback.totalTime)) / playback.totalTime : 0);

  function scrubAt(e: PointerEvent) {
    const rect = bar.getBoundingClientRect();
    playback.seek(playback.totalTime * Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width)));
  }

  function start(e: PointerEvent) {
    if (!session.drawing) return;
    scrubbing = true;
    wasPlaying = playback.playing;
    playback.playing = false;
    bar.setPointerCapture(e.pointerId);
    scrubAt(e);
  }

  function stop() {
    if (!scrubbing) return;
    scrubbing = false;
    playback.playing = wasPlaying && !playback.finished;
  }
</script>

<div bind:this={bar} class="scrubber" class:off={!session.drawing} class:active={scrubbing} role="slider" aria-label="Playback position" aria-valuenow={Math.round(percent)} tabindex="0"
  onpointerdown={start} onpointermove={(e) => scrubbing && scrubAt(e)} onpointerup={stop} onpointercancel={stop}>
  <div class="track"><div class="fill" style:width="{percent}%"></div></div><div class="knob" style:left="{percent}%"></div>
</div>

<style>
  .scrubber { flex:1; min-width:140px; height:24px; position:relative; cursor:pointer; touch-action:none; }
  .track { position:absolute; left:0; right:0; top:50%; height:6px; margin-top:-3px; background:var(--sunken); border-radius:3px; overflow:hidden; }
  .fill { height:100%; width:0; background:var(--accent); border-radius:3px; }
  .knob { position:absolute; top:50%; width:16px; height:16px; margin:-8px 0 0 -8px; border-radius:50%; background:#fff; border:2px solid var(--accent); left:0; transform:scale(.6); opacity:0; transition:opacity .15s, transform .15s; }
  .scrubber:hover .knob, .scrubber.active .knob, .scrubber:focus-visible .knob { opacity:1; transform:scale(1); }
  .off { pointer-events:none; opacity:.5; }
</style>
