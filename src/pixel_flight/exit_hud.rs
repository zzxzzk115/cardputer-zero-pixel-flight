use mirui::prelude::*;
use mirui::render::texture::{ColorFormat, Texture};
use mirui::ui::widgets::{Image, ImageSource};

#[mirui::model]
pub(super) struct ExitHud {
    #[observe]
    pub fill: i32,
    #[observe]
    pub top: i32,
}

#[mirui::model]
impl ExitHud {
    pub fn place(&mut self, fill: i32, top: i32) {
        self.fill = fill;
        self.top = top;
    }
}

pub(super) const TRACK: i32 = 212;
pub(super) const HEIGHT: i32 = 24;
const MESSAGE: &[u8] = b"HOLD ESC TO EXIT";
const LABEL_WIDTH: usize = (MESSAGE.len() * 6 - 1) * 2;

fn glyph(letter: u8) -> [u8; 7] {
    match letter {
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'C' => [14, 17, 16, 16, 16, 17, 14],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'I' => [14, 4, 4, 4, 4, 4, 14],
        b' ' => [0; 7],
        _ => unreachable!("unknown exit hint glyph"),
    }
}

fn pixel_label() -> ImageSource {
    // Bake 2×2 physical pixels per dot. The widget uses this exact texture size.
    let mut pixels = vec![0; LABEL_WIDTH * 14 * 4];
    for (i, &letter) in MESSAGE.iter().enumerate() {
        for (y, bits) in glyph(letter).into_iter().enumerate() {
            for x in 0..5 {
                if bits & (16 >> x) != 0 {
                    for dy in 0..2 {
                        let pos = ((y * 2 + dy) * LABEL_WIDTH + (i * 6 + x) * 2) * 4;
                        pixels[pos..pos + 8]
                            .copy_from_slice(&[255, 246, 220, 255, 255, 246, 220, 255]);
                    }
                }
            }
        }
    }
    Texture::from_vec(pixels, LABEL_WIDTH as u16, 14, ColorFormat::RGBA8888)
        .expect("fixed HUD label size")
        .into()
}

#[compose]
pub(super) fn exit_strip(hud: model!(ExitHud)) -> Entity {
    ui! {
        View(position: Position::Absolute, left: (320 - TRACK) / 2, top: ${hud.top()},
             width: TRACK, height: HEIGHT, bg_color: Color::rgb(13, 25, 44),
             clip_children: true) [mirui::ui::IgnoreHitTest] {
            View(position: Position::Absolute, left: 0, top: 0, width: ${hud.fill()},
                 height: HEIGHT, bg_color: Color::rgb(32, 103, 100))
            Image(position: Position::Absolute, left: (TRACK - LABEL_WIDTH as i32) / 2, top: 5,
                  width: LABEL_WIDTH as i32, height: 14, src: pixel_label())
        }
    }
}
