# rusure

A small robot that draws what its camera sees.

![rusure](docs/images/robot.jpg)

The ESP32-CAM takes a photo. The browser turns it into pen lines (Rust + WebAssembly). The robot arm draws them on paper.

Course project: Introduction to Computer Vision and Robotics, Faculty of AI, Kafrelsheikh University.

## Try it

```sh
bun run setup
bun run dev
```

Get the two models first: see [Setup](docs/setup.md#models). No robot? The app simulates the drawing in 3D.

## Docs

- [How it works](docs/how-it-works.md)
- [Hardware](docs/hardware.md): parts, cost, wiring, printing
- [Setup](docs/setup.md): tools, commands, flashing
- [Presentation](docs/presentation/rusure.pdf) (PDF) and [circuit diagram](docs/images/wiring.png)

## Credits

- Robot design: matixovi, [MakerWorld 978425](https://makerworld.com/en/models/978425)
- Face detector: YuNet, OpenCV Zoo
- Line-art model: Informative Drawings, ONNX export by rocca
