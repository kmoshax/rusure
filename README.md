<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/logo-dark.svg">
    <img src="docs/images/logo.svg" width="120" alt="rusure logo">
  </picture>
</p>

<h1 align="center">rusure?</h1>

<p align="center">A small robot that draws what its camera sees.<br><i>Squint to see it.</i></p>

![rusure](docs/images/robot.jpg)

The ESP32-CAM takes a photo. The browser turns it into pen lines (Rust + WebAssembly). The robot arm draws them on paper.

The name means "are you sure?". The drawings are made of simple pen lines, so you may have to squint to see the picture.

Course project: Introduction to Computer Vision and Robotics, Faculty of AI, Kafrelsheikh University.

## Try it

```sh
bun run setup
bun run dev
```

Get the two models first: see [Setup](docs/setup.md#models). No robot? The app simulates the drawing in 3D.

## Docs

- [How it works](docs/how-it-works.md)
- [Hardware](docs/hardware.md): parts and cost, wiring, 3D printing
- [Setup](docs/setup.md): tools, commands, flashing
- [Presentation](docs/presentation/rusure.pdf) (PDF) and [circuit diagram](docs/images/wiring.png)

## Team a+

- Karim Hossam Ghoneim (team leader)
- Ahmed Ibrahim El-Beshlawy
- Ahmed Ashraf Moussa
- Ahmed El-Saeed Ramadan
- Ahmed Magd Osman
- Ahmed Mohamed Ghaly

Supervisors: Dr. Tamer Medhat, Eng. Hagar Ghazy, Eng. Abdelraouf Hawash.

## Credits

- Robot design: matixovi, [MakerWorld 978425](https://makerworld.com/en/models/978425)
- Face detector: YuNet, OpenCV Zoo
- Line-art model: Informative Drawings, ONNX export by rocca
