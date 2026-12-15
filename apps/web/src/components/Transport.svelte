<script lang="ts">
  import Segmented from "./ui/Segmented.svelte";
  import Scrubber from "./Scrubber.svelte";
  import { playback, SPEEDS } from "../lib/playback.svelte";
  import { session } from "../lib/session.svelte";
  import { formatClock } from "../lib/format";
  import { ICON } from "../lib/icons";

  const SPEED_OPTIONS = SPEEDS.map((value) => ({ value, label: `${value}×` }));

  const playIcon = $derived(playback.playing ? ICON.pause : playback.finished ? ICON.replay : ICON.play);
  const shownTime = $derived(Math.min(playback.time, playback.totalTime));
</script>

<div class="transport">
  <button class="play" disabled={!session.drawing} title="Play / pause (Space)" aria-label={playback.playing ? "Pause" : "Play"} onclick={() => playback.togglePlay()}>{@html playIcon}</button>
  <button class="iconbtn" disabled={!session.drawing} title="Restart (R)" aria-label="Restart" onclick={() => playback.restart()}><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/></svg></button>
  <Scrubber />
  <span class="clock">{formatClock(shownTime)} / {formatClock(playback.totalTime)}</span>
  <div class="speed">
    <Segmented options={SPEED_OPTIONS} value={playback.speed} onselect={(speed) => (playback.speed = speed)} compact title="Playback speed ([ and ])" />
  </div>
</div>

<style>
  .transport { display:flex; align-items:center; gap:12px; padding:12px 14px; border-top:1px solid var(--line); flex-wrap:wrap; }
  .play { width:40px; height:40px; border-radius:50%; border:0; background:var(--accent); color:#fff; display:grid; place-items:center; cursor:pointer; flex:none; transition:background .12s, transform .08s; }
  .play:hover:not(:disabled) { background:var(--accent-hov); }
  .play:active:not(:disabled) { transform:scale(.95); }
  .play:disabled { background:var(--sunken); color:var(--dim); cursor:not-allowed; }
  .play :global(svg) { width:16px; height:16px; }
  .clock { font:500 12.5px var(--mono); color:var(--text-2); min-width:92px; text-align:center; }
  .speed { display:contents; }
  @media (max-width: 760px) {
    .speed { display:block; order:5; flex-basis:100%; }
  }
</style>
