# How it works

```
camera --photo--> vision --lines--> plot --angles--> servos --> pen
```

## Vision (`crates/vision`)

Picks one of three styles:

| Style | Used for | How |
|---|---|---|
| Graphic | Logos, text, icons | Reduce colors, trace each shape's edge. |
| Portrait | A face is found | Crop the face, run the line-art model, keep only the person. |
| Scene | Everything else | Run the line-art model on the whole photo. |

Then the lines are thinned, traced, smoothed and fitted to the 74 x 90 mm page.

## Plot (`crates/plot`)

- Orders the lines so the pen travels less.
- Finds both servo angles for every point (inverse kinematics).
- Slows down at sharp corners.
- Simulates servo play, so the app shows how the real drawing will look.

The same code runs in the browser and on the robot.

## Folders

| Folder | What |
|---|---|
| `apps/web` | The web app (Svelte) |
| `apps/robot` | Robot firmware (Rust, ESP32) |
| `apps/camera` | Camera firmware (Arduino) |
| `crates/vision` | Photo to lines |
| `crates/plot` | Lines to servo angles |
| `crates/wasm` | Connects the Rust code to the browser |
| `tools` | Build and flash scripts |
| `hardware` | 3D print files |
| `samples` | Test photos |
