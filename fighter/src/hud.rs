use crate::{Combat, Player, Point, Weapon, offset};

const GOLD: u32 = 0xff68ddff;
const RED: u32 = 0xff5c59ff;
const GREEN: u32 = 0xff94ff67;
const INK: u32 = 0xff21170e;
const WHITE: u32 = 0xffeffaff;

type Dot = (i32, i32, u32);

/// Project once per frame. The compact renderer can replay the short lists for each tile.
#[derive(Default)]
pub struct Hud {
    world: Vec<Dot>,
    panel: Vec<Dot>,
}
impl Hud {
    pub fn prepare(
        &mut self,
        game: &Combat,
        pilot: Player,
        [w, h]: [usize; 2],
        project: impl Fn(Point) -> Option<[i32; 2]>,
    ) {
        let (w, h) = (w as i32, h as i32);
        self.world.clear();
        self.panel.clear();
        let visible = |p| project(p).filter(|&[x, y]| x >= -8 && y >= -8 && x < w + 8 && y < h + 8);
        for shot in &game.shots {
            if let Some([x, y]) = visible(shot.position) {
                let color = if shot.hostile {
                    RED
                } else if shot.weapon == Weapon::Missile {
                    WHITE
                } else {
                    GOLD
                };
                self.world.push((x, y, color));
                if let Some([u, v]) = project(shot.previous) {
                    let dx = (u - x).clamp(-3, 3);
                    let dy = (v - y).clamp(-3, 3);
                    let n = dx.abs().max(dy.abs());
                    for i in 1..=n {
                        self.world.push((x + dx * i / n, y + dy * i / n, color));
                    }
                }
                if shot.weapon == Weapon::Missile {
                    self.world.push((x + 1, y, GOLD));
                }
            }
        }
        for b in &game.blasts {
            if let Some([x, y]) = visible(b.position) {
                let r = (1. + b.age * 13.) as i32;
                for (a, b) in [
                    (r, 0),
                    (-r, 0),
                    (0, r),
                    (0, -r),
                    (r * 2 / 3, r * 2 / 3),
                    (-r * 2 / 3, r * 2 / 3),
                    (r * 2 / 3, -r * 2 / 3),
                    (-r * 2 / 3, -r * 2 / 3),
                ] {
                    self.world.push((x + a, y + b, GOLD));
                    self.world.push((x + a, y + b + 1, RED));
                }
            }
        }
        if game.rescue > 0. {
            if let Some([x, y]) = visible(game.eject_at) {
                let y = y - ((3. - game.rescue) * 8.).min(13.) as i32;
                for (dx, dy) in [
                    (-3, 0),
                    (-2, -1),
                    (-1, -2),
                    (0, -2),
                    (1, -2),
                    (2, -1),
                    (3, 0),
                    (-2, 1),
                    (2, 1),
                    (-1, 2),
                    (1, 2),
                    (0, 3),
                    (0, 4),
                ] {
                    self.world.push((x + dx, y + dy, WHITE));
                }
            }
        } else {
            if let Some([x, y]) = visible(offset(pilot.position, pilot.nose, 145.)) {
                for (a, b) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
                    self.world.push((x + a, y + b, GREEN));
                }
            }
            for (slot, e) in game.enemies.iter().enumerate().filter(|(_, e)| e.alive()) {
                if let Some([x, y]) = visible(e.position) {
                    if game.lock == Some(slot) {
                        for dx in [-4, 4] {
                            for dy in [-3, 3] {
                                self.world.push((x + dx, y + dy, GREEN));
                                self.world.push((x + dx - dx.signum(), y + dy, GREEN));
                            }
                        }
                    } else {
                        self.world.push((x, y - 4, RED));
                    }
                }
            }
        }
        // Compact 3x5 numerals keep the HUD legible at native display scaling.
        let mut x = 1;
        for (icon, n, color) in [
            (b'G', game.gun.rounds as u32, GOLD),
            (b'M', game.missiles.rounds as u32, WHITE),
            (b'K', game.kills, GREEN),
        ] {
            glyph(&mut self.panel, x, 1, icon, color);
            x += 4;
            let reload = match icon {
                b'G' => game.gun.reload,
                b'M' => game.missiles.reload,
                _ => 0.,
            };
            if reload > 0. {
                glyph(&mut self.panel, x, 1, b'R', RED);
                x += 4;
                glyph(&mut self.panel, x, 1, b'0' + reload.ceil() as u8, RED);
                x += 4;
            } else {
                let mut digits = [0; 3];
                let mut value = n.min(999);
                for d in digits.iter_mut().rev() {
                    *d = b'0' + (value % 10) as u8;
                    value /= 10;
                }
                let start = if n >= 100 {
                    0
                } else if n >= 10 {
                    1
                } else {
                    2
                };
                for d in &digits[start..] {
                    glyph(&mut self.panel, x, 1, *d, color);
                    x += 4;
                }
            }
            x += 2;
        }
        for i in 0..3 {
            let x = w - 13 + i * 4;
            for a in 0..3 {
                for b in 0..3 {
                    self.panel.push((
                        x + a,
                        2 + b,
                        if i < i32::from(game.hull) { GREEN } else { INK },
                    ));
                }
            }
        }
        let (word, color): (&[u8], u32) = if game.rescue > 0. {
            (b"EJECT", GOLD)
        } else if game.slow > 0. {
            (b"DODGE", GREEN)
        } else if game.hit_flash > 0. {
            (b"HIT", RED)
        } else if game.incoming {
            (b"MISSILE", RED)
        } else {
            (&[], WHITE)
        };
        let left = (w - word.len() as i32 * 4) / 2;
        for (i, &c) in word.iter().enumerate() {
            glyph(&mut self.panel, left + i as i32 * 4, 9, c, color);
        }
    }
    pub fn scene_pixels(&self) -> impl Iterator<Item = &(i32, i32, u32)> {
        self.world.iter()
    }
    pub fn hud_pixels(&self) -> impl Iterator<Item = &(i32, i32, u32)> {
        self.panel.iter()
    }
}
fn glyph(out: &mut Vec<Dot>, x: i32, y: i32, c: u8, color: u32) {
    let rows = match c {
        b'0' => [7, 5, 5, 5, 7],
        b'1' => [2, 6, 2, 2, 7],
        b'2' => [7, 1, 7, 4, 7],
        b'3' => [7, 1, 7, 1, 7],
        b'4' => [5, 5, 7, 1, 1],
        b'5' => [7, 4, 7, 1, 7],
        b'6' => [7, 4, 7, 5, 7],
        b'7' => [7, 1, 2, 2, 2],
        b'8' => [7, 5, 7, 5, 7],
        b'9' => [7, 5, 7, 1, 7],
        b'G' => [7, 4, 5, 5, 7],
        b'M' => [5, 7, 7, 5, 5],
        b'K' => [5, 6, 4, 6, 5],
        b'R' => [6, 5, 6, 5, 5],
        b'E' => [7, 4, 6, 4, 7],
        b'J' => [1, 1, 1, 5, 7],
        b'C' => [7, 4, 4, 4, 7],
        b'T' => [7, 2, 2, 2, 2],
        b'D' => [6, 5, 5, 5, 6],
        b'O' => [7, 5, 5, 5, 7],
        b'H' => [5, 5, 7, 5, 5],
        b'I' => [7, 2, 2, 2, 7],
        b'S' => [7, 4, 7, 1, 7],
        b'L' => [4, 4, 4, 4, 7],
        _ => [0; 5],
    };
    for (dy, row) in rows.iter().enumerate() {
        for dx in 0..3 {
            out.push((
                x + dx,
                y + dy as i32,
                if row & (4 >> dx) != 0 { color } else { INK },
            ));
        }
    }
}
