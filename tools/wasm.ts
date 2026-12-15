import { run } from "./run";

run(["cargo", "build", "-p", "wasm", "--release", "--target", "wasm32-unknown-unknown"]);
run([
  "wasm-bindgen",
  "--target", "web",
  "--out-dir", "apps/web/src/lib/engine/pkg",
  "target/wasm32-unknown-unknown/release/wasm.wasm",
]);
