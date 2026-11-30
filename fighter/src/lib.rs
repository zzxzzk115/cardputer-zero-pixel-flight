//! Arcade combat for the Cardputer port. Positions use Pixel Flight's X/Y plane and Z altitude.
pub mod hud;
#[cfg(test)]
mod tests;

pub type Point = [f32; 3];
pub const CONTACTS: usize = 3;
const SHOT_LIMIT: usize = 64;
const BLAST_LIMIT: usize = 12;
const RESCUE_TIME: f32 = 3.0;

fn offset(a: Point, b: Point, scale: f32) -> Point {
    std::array::from_fn(|i| a[i] + b[i] * scale)
}
fn delta(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(v: Point) -> Point {
    let length = dot(v, v).sqrt().max(0.0001);
    v.map(|x| x / length)
}
fn heading(yaw: f32) -> Point {
    [yaw.sin(), -yaw.cos(), 0.0]
}
fn segment_hits(a: Point, b: Point, target: Point, radius: f32) -> bool {
    let path = delta(b, a);
    let t = (dot(delta(target, a), path) / dot(path, path).max(0.0001)).clamp(0.0, 1.0);
    let miss = delta(target, offset(a, path, t));
    dot(miss, miss) <= radius * radius
}

#[derive(Clone, Copy)]
pub struct Player {
    pub position: Point,
    pub nose: Point,
    pub yaw: f32,
    pub rolling: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Enemy {
    pub position: Point,
    pub yaw: f32,
    pub bank: f32,
    hp: u8,
    respawn: f32,
    fire_in: f32,
    salvo: u8,
    generation: u32,
}
impl Enemy {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    fn spawn(&mut self, slot: usize, player: Player) {
        let distance = [155., 230., 250.][slot];
        let side = [0., -100., 105.][slot];
        let nose = heading(player.yaw);
        let mut pos = offset(player.position, nose, distance);
        pos = offset(pos, [-nose[1], nose[0], 0.], side);
        pos[2] += [0., 12., -8.][slot];
        *self = Self {
            position: pos,
            yaw: player.yaw + [0., 1.1, -1.3][slot],
            hp: 3,
            fire_in: 3.0 + slot as f32 * 1.4,
            generation: self.generation.wrapping_add(1),
            ..Self::default()
        };
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Weapon {
    Cannon,
    Missile,
}
#[derive(Clone, Copy)]
pub struct Shot {
    pub position: Point,
    pub previous: Point,
    pub hostile: bool,
    pub weapon: Weapon,
    direction: Point,
    target: Option<(usize, u32)>,
    life: f32,
}
impl Shot {
    fn new(position: Point, direction: Point, hostile: bool, weapon: Weapon) -> Self {
        Self {
            position,
            previous: position,
            direction: unit(direction),
            hostile,
            weapon,
            target: None,
            life: if weapon == Weapon::Missile { 4.0 } else { 1.3 },
        }
    }
}
pub struct Blast {
    pub position: Point,
    pub age: f32,
}
pub struct Magazine {
    pub rounds: u16,
    pub reload: f32,
    capacity: u16,
}
impl Magazine {
    fn new(capacity: u16) -> Self {
        Self {
            rounds: capacity,
            capacity,
            reload: 0.,
        }
    }
    fn use_round(&mut self) -> bool {
        if self.rounds == 0 {
            return false;
        }
        self.rounds -= 1;
        if self.rounds == 0 {
            self.reload = 5.;
        }
        true
    }
    fn update(&mut self, dt: f32) {
        if self.rounds == 0 {
            self.reload = (self.reload - dt).max(0.);
            if self.reload == 0. {
                self.rounds = self.capacity;
            }
        }
    }
}
pub struct Combat {
    pub enemies: [Enemy; CONTACTS],
    pub shots: Vec<Shot>,
    pub blasts: Vec<Blast>,
    pub gun: Magazine,
    pub missiles: Magazine,
    pub lock: Option<usize>,
    pub kills: u32,
    pub hull: u8,
    pub rescue: f32,
    pub slow: f32,
    pub eject_at: Point,
    pub hit_flash: f32,
    pub incoming: bool,
    firing: bool,
    trigger_edge: bool,
    pub missile_pressed: bool,
    initial: bool,
    age: f32,
    gun_delay: f32,
    invulnerable: f32,
}
impl Default for Combat {
    fn default() -> Self {
        Self {
            enemies: [Enemy::default(); CONTACTS],
            shots: Vec::with_capacity(SHOT_LIMIT),
            blasts: Vec::with_capacity(BLAST_LIMIT),
            gun: Magazine::new(300),
            missiles: Magazine::new(6),
            lock: None,
            kills: 0,
            hull: 3,
            rescue: 0.,
            slow: 0.,
            eject_at: [0.; 3],
            hit_flash: 0.,
            incoming: false,
            firing: false,
            trigger_edge: false,
            missile_pressed: false,
            initial: true,
            age: 0.,
            gun_delay: 0.,
            invulnerable: 2.,
        }
    }
}
impl Combat {
    pub fn trigger(&mut self, down: bool) {
        self.trigger_edge |= down && !self.firing && self.rescue == 0.;
        self.firing = down && self.rescue == 0.;
    }
    pub fn release_inputs(&mut self) {
        self.firing = false;
        self.trigger_edge = false;
        self.missile_pressed = false;
    }
    pub fn time_scale(&self) -> f32 {
        if self.slow > 0. { 0.38 } else { 1. }
    }
    fn burst(&mut self, position: Point) {
        if self.blasts.len() == BLAST_LIMIT {
            self.blasts.swap_remove(0);
        }
        self.blasts.push(Blast { position, age: 0. });
    }
    fn eject(&mut self, at: Point) {
        self.eject_at = at;
        self.rescue = RESCUE_TIME;
        self.hull = 0;
        self.slow = 0.;
        self.incoming = false;
        self.release_inputs();
        self.shots.clear();
        self.lock = None;
        self.burst(at);
    }
    fn pick_target(&self, player: Player) -> Option<usize> {
        let mut best = None;
        let mut score = 0.95;
        for (slot, enemy) in self.enemies.iter().enumerate().filter(|(_, e)| e.alive()) {
            let v = delta(enemy.position, player.position);
            let d = dot(v, v).sqrt();
            if !(8.0..520.0).contains(&d) {
                continue;
            }
            let alignment = dot(player.nose, v) / d;
            if alignment > score {
                best = Some(slot);
                score = alignment;
            }
        }
        best
    }
    fn pilot_fire(&mut self, player: Player, dt: f32) {
        self.lock = self.pick_target(player);
        self.gun_delay = (self.gun_delay - dt).max(0.);
        let muzzle = offset(player.position, player.nose, 12.);
        let tapped = std::mem::take(&mut self.trigger_edge);
        if (self.firing || tapped)
            && self.gun_delay == 0.
            && self.shots.len() < SHOT_LIMIT
            && self.gun.use_round()
        {
            self.gun_delay = 0.08;
            self.shots
                .push(Shot::new(muzzle, player.nose, false, Weapon::Cannon));
        }
        if !std::mem::take(&mut self.missile_pressed) {
            return;
        }
        // A defensive launch intercepts an incoming missile and costs no offensive round.
        let counter = self
            .shots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.hostile && s.weapon == Weapon::Missile)
            .map(|(i, s)| {
                let d = delta(s.position, player.position);
                (i, dot(d, d))
            })
            .filter(|(_, d)| *d < 180. * 180.)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = counter {
            let incoming = self.shots.swap_remove(i);
            self.burst(incoming.position);
            return;
        }
        if let Some(id) = self.lock
            && self.shots.len() < SHOT_LIMIT
            && self.missiles.use_round()
        {
            let mut shot = Shot::new(muzzle, player.nose, false, Weapon::Missile);
            shot.target = Some((id, self.enemies[id].generation));
            self.shots.push(shot);
        }
    }
    fn fly_contacts(&mut self, player: Player, dt: f32, ground: &impl Fn(Point) -> f32) {
        for (slot, enemy) in self.enemies.iter_mut().enumerate() {
            if !enemy.alive() {
                enemy.respawn -= dt;
                if enemy.respawn > 0. {
                    continue;
                }
                enemy.spawn(slot, player);
            }
            let to_player = delta(player.position, enemy.position);
            let range = dot(to_player, to_player).sqrt();
            if range > 730. {
                enemy.spawn(slot, player);
                continue;
            }
            // The lead contact extends ahead of the pilot. The other two turn in for passes.
            let pursuit = slot != 0 || range > 270.;
            let wanted = if pursuit {
                to_player[0].atan2(-to_player[1])
            } else {
                player.yaw + 0.32 * (self.age * 0.7).sin()
            };
            let error = (wanted - enemy.yaw + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            let turn = error.clamp(-1.1, 1.1);
            enemy.yaw += turn * dt;
            enemy.bank = turn * 0.55;
            let nose = heading(enemy.yaw);
            enemy.position = offset(enemy.position, nose, dt * if pursuit { 91. } else { 83. });
            let altitude = player.position[2] + (self.age * 0.45 + slot as f32).sin() * 9.;
            enemy.position[2] = ((altitude - enemy.position[2]).clamp(-17., 17.) * dt
                + enemy.position[2])
                .max(ground(enemy.position) + 9.);
            enemy.fire_in -= dt;
            if enemy.fire_in <= 0.
                && range > 12.
                && range < 340.
                && dot(unit(to_player), nose) > 0.62
                && self.shots.len() < SHOT_LIMIT
            {
                enemy.salvo = enemy.salvo.wrapping_add(1);
                let weapon = if enemy.salvo % 4 == 0 {
                    Weapon::Missile
                } else {
                    Weapon::Cannon
                };
                enemy.fire_in =
                    if weapon == Weapon::Missile { 2.8 } else { 1.05 } + slot as f32 * 0.18;
                self.shots
                    .push(Shot::new(enemy.position, to_player, true, weapon));
            }
        }
    }
    fn projectiles(&mut self, player: Player, dt: f32, ground: &impl Fn(Point) -> f32) {
        self.incoming = false;
        let mut index = 0;
        while index < self.shots.len() {
            let shot = &mut self.shots[index];
            let missile = shot.weapon == Weapon::Missile;
            if missile {
                let aim = if shot.hostile {
                    Some(player.position)
                } else {
                    shot.target.and_then(|(i, gen_id)| {
                        let e = &self.enemies[i];
                        (e.alive() && e.generation == gen_id).then_some(e.position)
                    })
                };
                if let Some(aim) = aim {
                    let desired = unit(delta(aim, shot.position));
                    let turn = if shot.hostile { 2.8 } else { 7. };
                    shot.direction = unit(offset(
                        shot.direction,
                        delta(desired, shot.direction),
                        (dt * turn).min(1.),
                    ));
                }
            }
            let speed = match (missile, shot.hostile) {
                (true, true) => 175.,
                (true, false) => 280.,
                (false, true) => 265.,
                (false, false) => 410.,
            };
            shot.previous = shot.position;
            shot.position = offset(shot.position, shot.direction, dt * speed);
            shot.life -= dt;
            let mut hit = None;
            if shot.hostile {
                let near = segment_hits(shot.previous, shot.position, player.position, 24.);
                self.incoming |= missile
                    && dot(
                        delta(player.position, shot.position),
                        delta(player.position, shot.position),
                    ) < 180. * 180.;
                if near && player.rolling {
                    if missile {
                        self.slow = 1.3;
                    }
                    shot.life = 0.;
                } else if segment_hits(shot.previous, shot.position, player.position, 7.) {
                    shot.life = 0.;
                    if self.invulnerable <= 0. {
                        self.hull = self.hull.saturating_sub(if missile { 2 } else { 1 });
                        self.invulnerable = 0.65;
                        self.hit_flash = 0.32;
                        hit = Some(player.position);
                    }
                }
            } else {
                for enemy in &mut self.enemies {
                    if enemy.alive()
                        && segment_hits(shot.previous, shot.position, enemy.position, 9.)
                    {
                        enemy.hp = enemy.hp.saturating_sub(if missile { 3 } else { 1 });
                        if !enemy.alive() {
                            self.kills += 1;
                            enemy.respawn = 3.;
                        }
                        hit = Some(enemy.position);
                        shot.life = 0.;
                        break;
                    }
                }
            }
            let expired = shot.life <= 0. || shot.position[2] < ground(shot.position);
            if expired {
                self.shots.swap_remove(index);
            } else {
                index += 1;
            }
            if let Some(pos) = hit {
                self.burst(pos);
            }
        }
    }
    /// Returns true once the pilot is rescued and the flight model should respawn.
    pub fn step(
        &mut self,
        player: Player,
        real_dt: f32,
        dt: f32,
        ground: impl Fn(Point) -> f32,
    ) -> bool {
        self.slow = (self.slow - real_dt).max(0.);
        self.hit_flash = (self.hit_flash - dt).max(0.);
        self.invulnerable = (self.invulnerable - dt).max(0.);
        for b in &mut self.blasts {
            b.age += dt;
        }
        self.blasts.retain(|b| b.age < 0.55);
        if self.rescue > 0. {
            self.rescue = (self.rescue - real_dt).max(0.);
            if self.rescue == 0. {
                let kills = self.kills;
                *self = Self::default();
                self.kills = kills;
                return true;
            }
            return false;
        }
        if self.initial {
            for (i, e) in self.enemies.iter_mut().enumerate() {
                e.spawn(i, player);
            }
            self.initial = false;
        }
        self.age += dt;
        self.gun.update(dt);
        self.missiles.update(dt);
        self.fly_contacts(player, dt, &ground);
        self.pilot_fire(player, dt);
        self.projectiles(player, dt, &ground);
        if self.hull == 0 || player.position[2] <= ground(player.position) + 1.5 {
            self.eject(player.position);
        }
        false
    }
}
