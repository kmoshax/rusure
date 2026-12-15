# Hardware

The robot is the [Scara 2D Drawing Robot](https://makerworld.com/en/models/978425) by matixovi, printed as is.
Two servos move two arms that meet at the pen. A third servo lifts the pen.

## Wiring

![wiring](images/wiring.png)

- Left arm: GPIO14. Right arm: GPIO27. Pen lift: GPIO13.
- Servos and camera take 5 V from the breadboard.
- Join the ESP32 GND with the servo GND.

## Parts

| Part | Qty | Cost (EGP) |
|---|---|---|
| Printed parts (PLA, about 53 g) | 12 | TODO |
| ESP32 DevKit | 1 | TODO |
| ESP32-CAM with OV2640 | 1 | TODO |
| ESP32-CAM-MB (to flash the camera) | 1 | TODO |
| SG90 servo | 3 | TODO |
| 5 V 2 A USB charger | 1 | TODO |
| USB breakout board | 1 | TODO |
| 1000 uF capacitor (stops resets) | 1 | TODO |
| Breadboard and wires | 1 | TODO |
| Screws: 2x10, M3x8, M3x40 | 10, 5, 2 | TODO |
| Pen (up to 9.8 mm thick) | 1 | TODO |
| **Total** | | **TODO** |

## Printing

All parts fit on one 180 x 180 mm plate. PLA, 0.16 mm layers, 15% infill, no supports.

- Bambu: open `hardware/Scara Drawing Robot v1.1.3mf`.
- Others: print `hardware/parts/*.stl`, two of `arm_short` and `arm_lock`.

## Known problems

- SG90 servos have play, so lines zigzag a little. MG90S should help.
- The pen holder is loose, and the lift tilts the arm.
