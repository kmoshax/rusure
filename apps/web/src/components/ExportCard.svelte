<script lang="ts">
  import Card from "./ui/Card.svelte";
  import { session } from "../lib/session.svelte";
  import { downloadSvg, downloadPng } from "../lib/export";
  import { sendToRobot } from "../lib/app";
  import { ROBOT_URL } from "../lib/robot";
  import { toast } from "../lib/toasts.svelte";
  import { ICON } from "../lib/icons";

  let { pageCanvas }: { pageCanvas?: HTMLCanvasElement } = $props();

  let sending = $state(false);
  let note = $state("Join the robot's Wi-Fi, then send");

  async function send() {
    sending = true;
    note = "Sending…";
    try {
      await sendToRobot();
      note = "Sent. The robot is drawing.";
    } catch (error) {
      const message = (error as Error).message;
      note = "Could not send: " + message;
      toast("Could not send to the robot at " + ROBOT_URL + ": " + message, true);
    } finally {
      sending = false;
    }
  }
</script>

<Card title="Export">
  <div class="two">
    <button class="btn block" disabled={!session.drawing} onclick={() => session.drawing && downloadSvg(session.drawing)}>{@html ICON.download}SVG</button>
    <button class="btn block" disabled={!session.drawing} onclick={() => session.drawing && pageCanvas && downloadPng(pageCanvas, session.drawing)}>{@html ICON.download}PNG</button>
  </div>
  <button class="btn primary lg" disabled={!session.drawing || sending} onclick={send}><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 2L11 13M22 2l-7 20-4-9-9-4z"/></svg>Send to robot</button>
  <p class="note">{note}</p>
</Card>

<style>
  .two { display:grid; grid-template-columns:1fr 1fr; gap:8px; }
  .note { font-size:11.5px; color:var(--muted); text-align:center; margin:-4px 0 0; }
</style>
