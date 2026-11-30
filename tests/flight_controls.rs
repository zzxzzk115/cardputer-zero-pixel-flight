use mirui::{
    input::event::{
        dispatch_input,
        input::{Key, PhysicalKey},
    },
    prelude::*,
};
use mirui_pixel_flight::{flight::View, setup_compact_app};

fn flight_path(key: Option<PhysicalKey>) -> [Fixed; 3] {
    let mut app = App::headless(320, 170);
    app.with_default_widgets().with_default_systems();
    let root = app.spawn_root().id();
    let game = setup_compact_app(&mut app, root);
    game.set_stick(Some([Fixed::ZERO; 2]));
    if let Some(k) = key {
        let event = Key {
            physical: Some(k),
            code: 0,
            pressed: true,
            repeat: Some(false),
            modifiers: None,
        };
        dispatch_input(&mut app.world, Some(root), &event.into(), 1, 320, 170);
    }
    for _ in 0..25 {
        game.advance(32, 320, 170, None);
    }
    game.player_position()
}

#[test]
fn fzxc_controls_the_expected_flight_axes() {
    use PhysicalKey::*;
    let neutral = flight_path(None);
    let left = flight_path(Some(KeyZ));
    let right = flight_path(Some(KeyC));
    let up = flight_path(Some(KeyF));
    let down = flight_path(Some(KeyX));
    assert!(up[1] > neutral[1] && down[1] < neutral[1]);
    // The initial jet faces north-east, so turning right increases its world X.
    assert!(left[0] < neutral[0] && right[0] > neutral[0]);
    for old in [KeyW, KeyA, KeyS, KeyD] {
        assert_eq!(flight_path(Some(old)), neutral);
    }
}

#[test]
fn missile_hits_through_all_camera_transitions() {
    let mut app = App::headless(320, 170);
    app.with_default_widgets().with_default_systems();
    let root = app.spawn_root().id();
    let game = setup_compact_app(&mut app, root);
    game.set_stick(Some([Fixed::ZERO; 2]));
    game.advance(33, 320, 170, None);
    game.key(PhysicalKey::KeyK, true, false);
    for view in [View::Chase, View::Cockpit, View::Overhead] {
        game.select_view(view);
        for _ in 0..18 {
            game.advance(33, 320, 170, None);
        }
        app.render().unwrap();
    }
    let (kills, _, missiles, _) = game.sortie();
    assert!(kills >= 1);
    assert_eq!(missiles, 5);
}
