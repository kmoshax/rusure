# Setup

## Tools

- [bun](https://bun.sh)
- Rust with `wasm32-unknown-unknown` and `wasm-bindgen-cli`
- Robot: the ESP Rust toolchain (`espup`) and `espflash`. Set `RUSURE_TOOLCHAIN` if it is not in `~/.local/share/o3s-rust`.
- Camera: `arduino-cli` with the `esp32` core

## Models

Put these in `models/`:

- `yunet.onnx`: [face_detection_yunet_2023mar.onnx](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet)
- `line_art.onnx`: [model.onnx](https://huggingface.co/rocca/informative-drawings-line-art-onnx)

## Commands

| Command | Does |
|---|---|
| `bun run dev` | Start the app at http://localhost:5173 |
| `bun run build` | Build the app |
| `bun run test` | Run the tests |
| `bun run firmware` | Build the robot firmware |
| `bun run ota` | Update the robot over Wi-Fi |

## Robot

The robot makes the Wi-Fi `rusure-setup`. Join it, then open http://192.168.71.1 to calibrate.
The app sends drawings to `POST /api/draw`.

First flash over USB:

```sh
espflash write-bin 0x0 apps/robot/out/rusure.bin
```

## Camera

Joins `rusure-setup` at 192.168.71.50. Photo: `/capture`. Video: `:81/stream`.

```sh
arduino-cli compile --upload --fqbn esp32:esp32:esp32cam -p /dev/ttyUSB0 apps/camera
```
