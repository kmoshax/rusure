# Hardware

The robot is the [Scara 2D Drawing Robot](https://makerworld.com/en/models/978425) by matixovi, printed as is.
Two servos move two arms that meet at the pen. A third servo lifts the pen.

## Wiring

![wiring](images/wiring.png)

- Left arm: GPIO13. Right arm: GPIO12. Pen lift: GPIO27.
- Servos and camera take 5 V from the breadboard.
- Join the ESP32 GND with the servo GND.

## Parts

Prices are rough estimates in Egyptian pounds, not receipts.

| Part | Qty | Cost (EGP) |
|---|---|---|
| Printed parts (PLA, about 53 g) | 12 | 150 |
| ESP32 DevKit | 1 | 350 |
| ESP32-CAM with OV2640 | 1 | 400 |
| ESP32-CAM-MB (to flash the camera) | 1 | 150 |
| SG90 servo | 3 | 270 |
| 5 V 2 A USB charger | 1 | 100 |
| USB breakout board | 1 | 50 |
| 1000 uF capacitor (stops resets) | 1 | 10 |
| Breadboard and wires | 1 | 90 |
| Screws: 2x10, M3x8, M3x40 | 10, 5, 2 | 30 |
| Pen (up to 9.8 mm thick) | 1 | 20 |
| **Total** | | **≈ 1,620** |

## Printing

All parts fit on one 180 x 180 mm plate. PLA, 0.16 mm layers, 15% infill, no supports.

Get the 3D files from [MakerWorld](https://makerworld.com/en/models/978425). They are not in this repo because they belong to matixovi.

- Bambu: open the `.3mf` project.
- Others: print the STL files, two of `arm_short` and `arm_lock`.

## Known problems

- SG90 servos have play, so lines zigzag a little. MG90S should help.
- The pen holder is loose, and the lift tilts the arm.
