# Pixel Flight 像素飞行 · Cardputer Zero

[English](README.md) · 简体中文

在 M5Stack Cardputer Zero 上驾驶像素战机，飞越群岛，与三架敌机交战。可以倾斜掌机驾驶，也可以用 **F/Z/X/C** 操纵。起飞时是追尾视角，按**空格**可切换视角。

![Cardputer Zero 实机追尾视角](store/screenshots/chase.png) ![内屏底部的长按退出进度条](store/screenshots/exit.png)

## 安装

将 [0.2.0 arm64 安装包](https://github.com/zzxzzk115/cardputer-zero-pixel-flight/releases/download/v0.2.0/cardputer-zero-pixel-flight_0.2.0_arm64.deb) 下载到 Cardputer Zero。在下载目录执行以下命令，然后从启动器打开 **Pixel Flight**。

```sh
sudo apt install ./cardputer-zero-pixel-flight_0.2.0_arm64.deb
```

## 飞行操作

起飞时用习惯的角度握稳掌机，游戏会用这个姿势作为中位。也可以全程用键盘飞行，按下方向键位时，对应轴优先使用键盘输入。

| 输入 | 操作 |
| --- | --- |
| **F** / **X** | 爬升 / 下降。使用体感时，抬起屏幕上沿可爬升，压低可下降。 |
| **Z** / **C** | 左转 / 右转。使用体感时，压低哪一侧，就向哪一侧转。 |
| **J** | 按住连发机炮。 |
| **K** | 出现绿色锁定框时，点按发射导弹。有导弹来袭时，点按可拦截。 |
| **L** | 点按翻滚。贴近来袭导弹时成功闪避会触发慢动作。 |
| V / G | 以当前姿势重新定中 / 开关体感 |
| 空格 | 循环切换视角，并响一声提示音 |
| 1 / 2 / 3 | 直接选择俯视 / 追尾 / 座舱 |
| Shift | 按住加速 |
| B / T | 切换僚机编队 / 切换日照 |
| M | 静音或恢复音乐和音效 |
| 长按 Esc 一秒 | 底部进度条填满后退出，提前松开可继续飞行 |

## 空战玩法

空中有三架敌机，朝向敌机时绿色方框表示已锁定。顶部的 G、M、K 分别显示机炮余弹、导弹余量和击落数，右上三格表示机体耐久。机炮备弹 300 发，导弹 6 枚，各自耗尽后装填 5 秒。拦截来袭导弹不消耗弹药，贴近时翻滚闪避会触发慢动作。机体耐久耗尽或俯冲撞地时，飞行员弹射，三秒后重新起飞。

## 渲染与音频

mirui 使用单缓冲 DRM 直接绘制到 320 × 170 内屏，目标帧率为 30 FPS。0.2.0 版在一次 18 秒的实机测试中同时开启体感和音频，切换了三个视角并击落一架敌机，平均 **25.95 FPS**，画面提交失败次数为零。SDL2 播放内嵌的 24 kHz 单声道音频，只有用空格切换视角时才会触发音效。

## 构建

在 arm64 Debian Bookworm 上安装 Rust 和 Cargo（CI 使用 Rust 1.100.0），然后在仓库目录执行：

```sh
sudo apt install build-essential git libsdl2-dev dpkg-dev python3
sh scripts/prepare-mirui.sh
cargo test --locked
sh scripts/package.sh
```

生成的安装包位于 `dist/`。准备脚本会检出已测试的 mirui 版本，并应用掌机输入和空战接入补丁。内屏可用时，运行 `/usr/share/APPLaunch/bin/mirui-pixel-flight --seconds 30` 可查看限时运行的帧率和音频统计。

## 鸣谢与许可

| 内容 | 作者与来源 |
| --- | --- |
| UI 框架、Pixel Flight 原作、飞机和 SpriteStack 渲染 | Benign X（W-Mai）及 mirui 贡献者，MIT 许可。[mirui](https://github.com/W-Mai/mirui) · [Pixel Flight 原作](https://github.com/W-Mai/mirui/tree/d624dda55a1f97a3652a09dc7005c668e5e37549/gallery/pixel-flight) |
| 空战玩法 | 参考 Dash 在 Forge 上的《fighter》，针对 Zero 用 Rust 重新实现。[原作试玩](https://forge.ui8.ai/share/frag_1eb8944c-57b1-42ca-a909-5c2d7e517c24) |
| 背景音乐 | Abstraction 的《**Go (No Vocal)**》，收录于 *Three Red Hearts*，CC0 许可。[itch.io 音乐包](https://tallbeard.itch.io/three-red-hearts-prepare-to-dev) · [Abstraction](https://abstractionmusic.com/) |
| 切换视角音效 | mOsh 的 **8bit-blip2.wav**，收录于 *Ultimate 8BIT SFX Library Vol 1*，CC0 许可。[itch.io 音效包](https://ef9.itch.io/ultimate-8bit-sfx-library-vol-1) |
| BMI270 坐标方向 | 屏幕坐标约定参考 [CardputerZero Compass](https://github.com/CardputerZero/Compass/blob/main/src/models/compass_pose.cpp) |

Cardputer Zero 移植代码采用 [MIT 许可](LICENSE)。[上游及字体许可](licenses/) · [音频转换与许可说明](assets/pixel-flight/CREDITS.md)
