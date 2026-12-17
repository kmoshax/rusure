<script lang="ts">
  import { onMount } from "svelte";
  import Header from "./components/Header.svelte";
  import SourcePicker from "./components/SourcePicker.svelte";
  import StylePicker from "./components/StylePicker.svelte";
  import TwinView from "./components/TwinView.svelte";
  import PaperPreview from "./components/PaperPreview.svelte";
  import Stats from "./components/Stats.svelte";
  import ExportCard from "./components/ExportCard.svelte";
  import BusyOverlay from "./components/BusyOverlay.svelte";
  import Toasts from "./components/Toasts.svelte";
  import Shortcuts from "./components/Shortcuts.svelte";
  import SettingsDialog from "./components/settings/SettingsDialog.svelte";
  import { playback } from "./lib/playback.svelte";
  import { source } from "./lib/source.svelte";
  import { loadPictureUrl } from "./lib/app";

  const MAX_FRAME_SECONDS = 0.1;

  let helpOpen = $state(false);
  let settingsOpen = $state(false);
  let pageCanvas = $state<HTMLCanvasElement>();

  onMount(() => {
    const startPicture = new URLSearchParams(location.search).get("img");
    if (startPicture) loadPictureUrl(startPicture);
    else source.set("esp");

    let lastFrame = performance.now(), frameRequest = 0;
    const frame = (now: number) => {
      frameRequest = requestAnimationFrame(frame);
      const dt = Math.min(MAX_FRAME_SECONDS, Math.max(0, (now - lastFrame) / 1000));
      lastFrame = now;
      playback.tick(dt);
      playback.twin?.render(dt);
    };
    frameRequest = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(frameRequest);
  });
</script>

<Header onhelp={() => (helpOpen = true)} onsettings={() => (settingsOpen = true)} />

<main>
  <section class="col">
    <SourcePicker />
    <StylePicker />
  </section>
  <TwinView />
  <section class="col right">
    <PaperPreview bind:canvas={pageCanvas} />
    <Stats />
    <ExportCard {pageCanvas} />
  </section>
</main>

<BusyOverlay />
<Toasts />
<Shortcuts bind:open={helpOpen} bind:settings={settingsOpen} />
<SettingsDialog bind:open={settingsOpen} />

<style>
  main { display:grid; grid-template-columns:320px minmax(0,1fr) 340px; gap:16px; padding:16px; min-height:0; }
  .col { min-height:0; overflow:auto; display:flex; flex-direction:column; gap:16px; scrollbar-width:thin; padding:2px; margin:-2px; }
  @media (max-width: 1200px) {
    main { grid-template-columns:300px minmax(0,1fr); grid-template-rows:minmax(520px, 1fr) auto; overflow:auto; }
    .right { grid-column:1 / -1; display:grid; grid-template-columns:repeat(auto-fit, minmax(290px, 1fr)); align-items:start; overflow:visible; }
  }
  @media (max-width: 760px) {
    main { display:flex; flex-direction:column; overflow:visible; padding:12px; gap:12px; }
    .col { overflow:visible; gap:12px; }
    /* Phone: the drawing and the send button come before the 3D view. */
    .right { order:2; }
    main > :global(:not(.col)) { order:3; }
  }
</style>
