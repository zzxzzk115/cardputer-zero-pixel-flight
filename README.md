# Pixel Flight for Cardputer Zero

English · [简体中文](README.zh-CN.md)

Fly a pixel jet over procedural islands on the M5Stack Cardputer Zero. Lower the right edge to bank right, or lift the top edge to climb. The game starts in chase view. Press **Space** to see the islands from overhead or from the cockpit.

![Chase view on the Cardputer Zero](store/screenshots/chase.png) ![Hold-to-exit bar on the built-in display](store/screenshots/exit.png)

## Install

Download `cardputer-zero-pixel-flight_0.1.0_arm64.deb` from [GitHub Releases](https://github.com/zzxzzk115/cardputer-zero-pixel-flight/releases). On the Cardputer Zero, run this command from the download directory, then open **Pixel Flight** in the launcher.

```sh
sudo apt install ./cardputer-zero-pixel-flight_0.1.0_arm64.deb
```

## Flight controls

Hold the device comfortably and keep it steady at launch to set the neutral position. You can fly entirely with the keyboard. A pressed direction key takes priority on its axis.

| Input | Action |
| --- | --- |
| Tilt left / right, or A / D | Turn left / right |
| Lift / lower the top edge, or W / S | Climb / descend |
| C / G | Recenter at the current angle / toggle tilt steering |
| Space | Cycle the camera and play a short blip |
| 1 / 2 / 3 | Select overhead / chase / cockpit directly |
| Shift | Hold to boost |
| F / T | Cycle the wingman formation / change the time of day |
| M | Mute or resume the soundtrack and effects |
| Hold Esc for one second | Fill the bottom bar to exit. Release early to keep flying. |

## Rendering and audio

mirui renders directly to one DRM buffer on the 320 × 170 internal display, with a 30 FPS target. A 76-second device test of the port averaged **27.61 FPS** with tilt steering and audio enabled. The soundtrack completed a full loop and the test recorded zero failed submissions. SDL2 plays the embedded mono 24 kHz audio. Only a camera change made with Space triggers a sound effect.

## Build

On arm64 Debian Bookworm, install Rust with Cargo (CI uses Rust 1.100.0) and the system build dependencies. From this repository, run:

```sh
sudo apt install build-essential git libsdl2-dev dpkg-dev python3
sh scripts/prepare-mirui.sh
cargo test --locked
sh scripts/package.sh
```

The package is written to `dist/`. The preparation script checks out the tested mirui revision and applies the analog-stick patch. With the internal display available, run `/usr/share/APPLaunch/bin/mirui-pixel-flight --seconds 30` for a timed FPS and audio report.

## Credits and licenses

| Contribution | Credit and source |
| --- | --- |
| UI framework, Pixel Flight game, aircraft and SpriteStack rendering | Benign X (W-Mai) and the mirui contributors, MIT. [mirui](https://github.com/W-Mai/mirui) · [Original Pixel Flight](https://github.com/W-Mai/mirui/tree/d624dda55a1f97a3652a09dc7005c668e5e37549/gallery/pixel-flight) |
| Soundtrack | **Go (No Vocal)** by Abstraction, from *Three Red Hearts*, CC0. [itch.io music pack](https://tallbeard.itch.io/three-red-hearts-prepare-to-dev) · [Abstraction](https://abstractionmusic.com/) |
| Camera switch sound | **8bit-blip2.wav** by mOsh, from *Ultimate 8BIT SFX Library Vol 1*, CC0. [itch.io sound pack](https://ef9.itch.io/ultimate-8bit-sfx-library-vol-1) |
| BMI270 axis orientation | Based on the screen coordinate convention in [CardputerZero Compass](https://github.com/CardputerZero/Compass/blob/main/src/models/compass_pose.cpp) |

The Cardputer Zero port is released under the [MIT license](LICENSE). [Upstream and font notices](licenses/) · [Audio conversion and licensing](assets/pixel-flight/CREDITS.md)
