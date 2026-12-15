import { ROOT, run } from "./run";

const ROBOT_OTA_URL = "http://192.168.71.1/api/ota";
const TIMEOUT_MS = 120_000;

if (!process.argv.includes("--no-build")) run(["bun", "tools/firmware.ts"]);

const response = await fetch(ROBOT_OTA_URL, {
  method: "POST",
  headers: { "Content-Type": "application/octet-stream" },
  body: Bun.file(`${ROOT}/apps/robot/out/rusure-app.bin`),
  signal: AbortSignal.timeout(TIMEOUT_MS),
});
console.log(response.status, await response.text());
if (!response.ok) process.exit(1);
