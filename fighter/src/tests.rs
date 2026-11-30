use super::*;
fn pilot() -> Player {
    Player {
        position: [0., 0., 110.],
        nose: [0., -1., 0.],
        yaw: 0.,
        rolling: false,
    }
}
fn fly(game: &mut Combat, p: Player, ticks: usize) {
    for _ in 0..ticks {
        game.step(p, 0.02, 0.02 * game.time_scale(), |_| 0.);
    }
}
#[test]
fn cannon_tap_between_frames_and_release() {
    let mut g = Combat::default();
    g.trigger(true);
    g.trigger(false);
    fly(&mut g, pilot(), 10);
    assert_eq!(g.gun.rounds, 299);
    g.trigger(true);
    fly(&mut g, pilot(), 15);
    g.release_inputs();
    let rounds = g.gun.rounds;
    fly(&mut g, pilot(), 15);
    assert!(rounds < 299);
    assert_eq!(g.gun.rounds, rounds);
}
#[test]
fn forward_lock_missile_kill_and_contact_replacement() {
    let mut g = Combat::default();
    let mut p = pilot();
    fly(&mut g, p, 1);
    assert_eq!(g.lock, Some(0));
    let generation = g.enemies[0].generation;
    g.missile_pressed = true;
    for _ in 0..100 {
        p.position[1] -= 92. * 0.02;
        fly(&mut g, p, 1);
        if g.kills > 0 {
            break;
        }
    }
    assert_eq!(g.kills, 1);
    assert_eq!(g.missiles.rounds, 5);
    assert!(!g.enemies[0].alive());
    fly(&mut g, p, 155);
    assert!(g.enemies[0].alive());
    assert_ne!(g.enemies[0].generation, generation);
}
#[test]
fn no_lock_keeps_ammo_and_empty_magazines_reload() {
    let mut g = Combat::default();
    let p = pilot();
    for e in &mut g.enemies {
        e.position = [0., 70., 110.];
        e.hp = 1;
    }
    g.missile_pressed = true;
    g.pilot_fire(p, 0.02);
    assert_eq!(g.lock, None);
    assert_eq!(g.missiles.rounds, 6);
    for mag in [&mut g.gun, &mut g.missiles] {
        for _ in 0..mag.capacity {
            assert!(mag.use_round());
        }
        assert!(!mag.use_round());
        mag.update(4.99);
        assert_eq!(mag.rounds, 0);
        mag.update(0.02);
        assert_eq!(mag.rounds, mag.capacity);
    }
}
#[test]
fn dodge_and_counter_are_distinct_defences() {
    let mut g = Combat::default();
    let mut p = pilot();
    p.rolling = true;
    let threat = Shot::new([0., -9., 110.], [0., 1., 0.], true, Weapon::Missile);
    g.shots.push(threat);
    g.projectiles(p, 0.02, &|_| 0.);
    assert_eq!(g.hull, 3);
    assert_eq!(g.slow, 1.3);
    assert!(g.shots.is_empty());
    g.shots.push(threat);
    g.missile_pressed = true;
    g.pilot_fire(p, 0.02);
    assert!(g.shots.is_empty());
    assert_eq!(g.missiles.rounds, 6);
}
#[test]
fn damage_ejection_and_rescue_restore_flight() {
    let mut g = Combat::default();
    let p = pilot();
    g.invulnerable = 0.;
    g.shots.push(Shot::new(
        [0., -8., 110.],
        [0., 1., 0.],
        true,
        Weapon::Missile,
    ));
    g.projectiles(p, 0.02, &|_| 0.);
    assert_eq!(g.hull, 1);
    g.kills = 4;
    g.step(p, 0.02, 0.02, |_| 110.);
    assert!(g.rescue > 0.);
    assert_eq!(g.hull, 0);
    let mut rescued = 0;
    for _ in 0..155 {
        rescued += g.step(p, 0.02, 0.02, |_| 0.) as u32;
    }
    assert_eq!(rescued, 1);
    assert_eq!(g.hull, 3);
    assert_eq!(g.kills, 4);
}
#[test]
fn swept_shots_and_caps_survive_a_long_sortie() {
    assert!(segment_hits([0.; 3], [0., 50., 0.], [0., 23., 0.], 2.));
    let mut g = Combat::default();
    let mut p = pilot();
    for tick in 0..3600 {
        p.yaw += 0.01;
        p.nose = heading(p.yaw);
        p.position = offset(p.position, p.nose, 1.8);
        g.trigger(true);
        g.missile_pressed = tick % 5 == 0;
        fly(&mut g, p, 1);
        assert!(g.shots.len() <= SHOT_LIMIT && g.blasts.len() <= BLAST_LIMIT);
    }
}
