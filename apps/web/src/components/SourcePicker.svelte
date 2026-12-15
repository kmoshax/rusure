<script lang="ts">
  import Card from "./ui/Card.svelte";
  import Segmented from "./ui/Segmented.svelte";
  import { ICON } from "../lib/icons";
  import { source, type SourceKind } from "../lib/source.svelte";
  import { session } from "../lib/session.svelte";
  import { canCapture, captureAndDraw } from "../lib/app";

  const SOURCES = [
    { value: "esp", label: "Robot", icon: ICON.robotCam },
    { value: "cam", label: "Webcam", icon: ICON.webcam },
    { value: "file", label: "Upload", icon: ICON.upload },
  ] satisfies { value: SourceKind; label: string; icon: string }[];

  let dragDepth = 0;
  let dragging = $state(false);

  const captureLabel = $derived(!session.engineReady ? "Waiting for engine…" : source.kind === "file" ? "Redraw" : "Capture & draw");

  function mountMedia(box: HTMLElement) {
    const media = source.media;
    if (!media) return;
    box.append(media);
    return () => media.remove();
  }

  function onCameraKey(e: KeyboardEvent) {
    if (e.key !== "Enter") return;
    e.stopPropagation();
    source.set("esp");
  }

  function onFileChosen(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    source.loadFile(input.files?.[0]);
    input.value = "";
  }

  function onDragEnter(e: DragEvent) {
    if (!e.dataTransfer?.types.includes("Files")) return;
    dragDepth++;
    dragging = true;
  }

  function onDragLeave() {
    if (--dragDepth > 0) return;
    dragDepth = 0;
    dragging = false;
  }

  function onDrop(e: DragEvent) {
    e.preventDefault();
    dragDepth = 0;
    dragging = false;
    if (e.dataTransfer?.files.length) source.loadFile(e.dataTransfer.files[0]);
  }

  function onPaste(e: ClipboardEvent) {
    const file = [...(e.clipboardData?.files ?? [])].find((f) => f.type.startsWith("image/"));
    if (file) source.loadFile(file);
  }
</script>

<svelte:window ondragenter={onDragEnter} ondragleave={onDragLeave} ondragover={(e) => e.preventDefault()} ondrop={onDrop} onpaste={onPaste} />

<Card title="Picture" step={1} done={canCapture()}>
  <Segmented options={SOURCES} value={source.kind} onselect={(kind) => source.set(kind)} tabs />
  {#if source.kind === "esp"}
    <div class="field">
      <label for="espUrl">ESP32-CAM stream URL</label>
      <div class="inrow">
        <input type="text" id="espUrl" bind:value={source.cameraUrl} spellcheck="false" onkeydown={onCameraKey}>
        <button class="btn" onclick={() => source.set("esp")}>Connect</button>
      </div>
    </div>
  {/if}
  <input type="file" accept="image/*" hidden bind:this={source.filePicker} onchange={onFileChosen}>
  <div class="src" class:has={!!source.media} class:streaming={source.streaming} class:drag={dragging} {@attach mountMedia}>
    <span class="live">LIVE</span>
    {#if source.empty}
      {@const empty = source.empty}
      <div class="empty">
        <div class="ic">{@html ICON[empty.icon]}</div>
        <div><strong>{empty.title}</strong>{#if empty.detail}<span class="mono detail">{empty.detail}</span>{:else}{empty.body}{/if}</div>
        <div class="acts">
          {#each empty.actions as [action, label] (action)}
            <button class="btn" onclick={() => source.act(action)}>{label}</button>
          {/each}
        </div>
      </div>
    {/if}
  </div>
  <button class="btn primary lg" disabled={!canCapture()} onclick={captureAndDraw}>
    {@html ICON.pen}
    <span>{captureLabel}</span><kbd class="k">Enter</kbd>
  </button>
</Card>

<style>
  .field label { display:block; font-size:12px; font-weight:500; color:var(--text-2); margin-bottom:6px; }
  .inrow { display:flex; gap:6px; }
  .src { position:relative; aspect-ratio:4/3; background:var(--surface-2); border:1.5px dashed var(--line-2); border-radius:var(--r); overflow:hidden; display:grid; place-items:center; transition:border-color .15s, background .15s; }
  .src.has { border:1px solid var(--line); background:#14161a; }
  .src.drag { border-color:var(--accent); border-style:dashed; background:var(--accent-soft); }
  .src :global(video), .src :global(img) { max-width:100%; max-height:100%; display:block; }
  .empty { text-align:center; padding:18px; display:flex; flex-direction:column; align-items:center; gap:8px; color:var(--muted); font-size:12.5px; }
  .ic { width:44px; height:44px; border-radius:12px; background:var(--surface); border:1px solid var(--line); display:grid; place-items:center; color:var(--text-2); }
  .ic :global(svg) { width:22px; height:22px; }
  .empty strong { color:var(--text); font-weight:600; font-size:13.5px; display:block; margin-bottom:2px; }
  .detail { font-size:11.5px; }
  .acts { display:flex; gap:6px; flex-wrap:wrap; justify-content:center; margin-top:4px; }
  .acts .btn { height:32px; font-size:12.5px; }
  .live { position:absolute; top:10px; left:10px; font-size:10.5px; font-weight:700; letter-spacing:.6px; padding:3px 8px; border-radius:6px; background:rgba(0,0,0,.55); color:#fff; display:none; }
  .live::before { content:"● "; color:#ff5a4a; }
  .streaming .live { display:block; }
</style>
