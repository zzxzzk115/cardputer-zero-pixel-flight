# Pixel Flight 像素飞行 · Cardputer Zero

[English](README.md) · 简体中文

在 M5Stack Cardputer Zero 上驾驶像素战机，掠过程序生成的群岛。压低掌机右侧就能右转，抬起屏幕上沿就能爬升。起飞时是追尾视角，按**空格**还能从空中俯瞰，或坐进座舱看前方的地平线。

![Cardputer Zero 实机追尾视角](store/screenshots/chase.png) ![内屏底部的长按退出进度条](store/screenshots/exit.png)

## 安装

从 [GitHub Releases](https://github.com/zzxzzk115/cardputer-zero-pixel-flight/releases) 下载 `cardputer-zero-pixel-flight_0.1.0_arm64.deb`。在 Cardputer Zero 上进入下载目录，执行下面的命令，再从启动器打开 **Pixel Flight**。

```sh
sudo apt install ./cardputer-zero-pixel-flight_0.1.0_arm64.deb
```

## 飞行操作

起飞时用习惯的角度握稳掌机，游戏会用这个姿势作为中位。也可以全程用键盘飞行，按下方向键位时，对应轴优先使用键盘输入。

| 输入 | 操作 |
| --- | --- |
| 左右倾斜，或 A / D | 左转 / 右转 |
| 抬起或压低屏幕上沿，或 W / S | 爬升 / 下降 |
| C / G | 以当前姿势重新定中 / 开关体感 |
| 空格 | 循环切换视角，并响一声提示音 |
| 1 / 2 / 3 | 直接选择俯视 / 追尾 / 座舱 |
| Shift | 按住加速 |
| F / T | 切换僚机编队 / 切换日照 |
| M | 静音或恢复音乐和音效 |
| 长按 Esc 一秒 | 底部进度条填满后退出，提前松开可继续飞行 |

## 渲染与音频

mirui 使用单缓冲 DRM 直接绘制到 320 × 170 内屏，目标帧率为 30 FPS。移植版在一次 76 秒的实机测试中同时开启体感和音频，平均 **27.61 FPS**，音乐完成一次循环，画面提交失败次数为零。SDL2 播放内嵌的 24 kHz 单声道音频，只有用空格切换视角时才会触发音效。

## 构建

在 arm64 Debian Bookworm 上安装 Rust 和 Cargo（CI 使用 Rust 1.100.0），然后在仓库目录执行：

```sh
sudo apt install build-essential git libsdl2-dev dpkg-dev python3
sh scripts/prepare-mirui.sh
cargo test --locked
sh scripts/package.sh
```

生成的安装包位于 `dist/`。准备脚本会检出已测试的 mirui 版本，并应用模拟摇杆补丁。内屏可用时，运行 `/usr/share/APPLaunch/bin/mirui-pixel-flight --seconds 30` 可查看限时运行的帧率和音频统计。

## 鸣谢与许可

| 内容 | 作者与来源 |
| --- | --- |
| UI 框架、Pixel Flight 原作、飞机和 SpriteStack 渲染 | Benign X（W-Mai）及 mirui 贡献者，MIT 许可。[mirui](https://github.com/W-Mai/mirui) · [Pixel Flight 原作](https://github.com/W-Mai/mirui/tree/d624dda55a1f97a3652a09dc7005c668e5e37549/gallery/pixel-flight) |
| 背景音乐 | Abstraction 的《**Go (No Vocal)**》，收录于 *Three Red Hearts*，CC0 许可。[itch.io 音乐包](https://tallbeard.itch.io/three-red-hearts-prepare-to-dev) · [Abstraction](https://abstractionmusic.com/) |
| 切换视角音效 | mOsh 的 **8bit-blip2.wav**，收录于 *Ultimate 8BIT SFX Library Vol 1*，CC0 许可。[itch.io 音效包](https://ef9.itch.io/ultimate-8bit-sfx-library-vol-1) |
| BMI270 坐标方向 | 屏幕坐标约定参考 [CardputerZero Compass](https://github.com/CardputerZero/Compass/blob/main/src/models/compass_pose.cpp) |

Cardputer Zero 移植代码采用 [MIT 许可](LICENSE)。[上游及字体许可](licenses/) · [音频转换与许可说明](assets/pixel-flight/CREDITS.md)
