<script lang="ts">
  import Card from "./ui/Card.svelte";
  import Setting from "./ui/Setting.svelte";
  import Switch from "./ui/Switch.svelte";
  import { session } from "../lib/session.svelte";
  import { playback } from "../lib/playback.svelte";
  import { resimulate } from "../lib/app";
</script>

<Card title="Simulation">
  <Setting title="Servo model" hint="Affects speed and backlash">
    <select bind:value={session.servo} onchange={resimulate}><option value="sg90">SG90 (stock)</option><option value="mg90s">MG90S</option><option value="ideal">Ideal</option></select>
  </Setting>
  <Setting title="Backlash compensation" hint="Corrects the servo dead-band">
    <Switch bind:checked={session.compensate} onchange={resimulate} />
  </Setting>
  <Setting title="Show pen-up travel" hint="On the paper preview">
    <Switch bind:checked={session.showTravel} onchange={() => playback.refresh()} />
  </Setting>
</Card>
