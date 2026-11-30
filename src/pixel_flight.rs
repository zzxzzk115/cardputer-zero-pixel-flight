mod audio;
mod exit_hold;
mod exit_hud;
mod iio;
mod tilt;

use super::Presented;
use audio::Audio;
use exit_hold::ExitHold;
use exit_hud::{ExitHud, HEIGHT, TRACK, exit_strip};
use iio::Imu;
use mirui::app::{plugin::Plugin, plugins::StdInstantClockPlugin};
use mirui::ecs::World;
use mirui::input::event::input::PhysicalKey;
use mirui::prelude::*;
use mirui::surface::{
    InputEvent,
    linux::{LinuxDrmConfig, ScaleMode, init_drm},
};
use mirui_pixel_flight::{flight::View, setup_compact_app};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};
use tilt::Tilt;

#[derive(Clone, Default)]
struct Shortcuts {
    exit: Rc<Cell<ExitHold>>,
    center: Rc<Cell<bool>>,
    toggle: Rc<Cell<bool>>,
}

impl<B: Surface, F: RendererFactory<B>> Plugin<B, F> for Shortcuts {
    fn build(&mut self, _: &mut App<B, F>) {}

    fn on_event(&mut self, _: &mut World, event: &InputEvent) -> bool {
        if matches!(
            event,
            InputEvent::HostFocus { focused: false }
                | InputEvent::HostVisibility { visible: false }
                | InputEvent::AppSuspend
        ) {
            self.exit.set(ExitHold::default());
        }
        let InputEvent::Key {
            physical: Some(key),
            pressed,
            repeat,
            ..
        } = event
        else {
            return false;
        };
        if *key == PhysicalKey::Escape {
            if *repeat != Some(true) {
                let mut hold = self.exit.get();
                hold.key(*pressed, Instant::now());
                self.exit.set(hold);
            }
            return true;
        }
        let flag = match key {
            PhysicalKey::KeyV => &self.center,
            PhysicalKey::KeyG => &self.toggle,
            _ => return false,
        };
        if *pressed && *repeat != Some(true) {
            flag.set(true)
        }
        true
    }
}

pub(super) fn run(args: &[&str]) -> Result<(), String> {
    let limit = match args {
        [_] => None,
        [_, "--seconds", value] => Some(Duration::from_secs(
            value.parse().map_err(|_| "invalid duration")?,
        )),
        _ => return Err("usage: mirui-pixel-flight [--seconds N]".into()),
    };
    let surface = init_drm(LinuxDrmConfig {
        card_path: "/dev/dri/cardputer-zero-internal",
        buffer_count: 1,
        scale: ScaleMode::Fixed(Fixed::ONE),
        ..Default::default()
    })
    .map_err(|e| e.to_string())?;
    let mut app = App::new(surface);
    let keys = Shortcuts::default();
    let frames = Presented::default();
    app.with_default_widgets()
        .with_default_systems()
        .add_plugin(StdInstantClockPlugin)
        .add_plugin(keys.clone())
        .add_plugin(frames.clone());
    let root = app.spawn_root().id();
    let game = setup_compact_app(&mut app, root);
    game.select_view(View::Chase);
    let hud = app.add_model(ExitHud { fill: 0, top: 170 }).finish();
    app.compose(root, exit_strip(hud.clone()));
    let mut last_strip = (0, 170);
    let mut imu = Imu::open()
        .map_err(|e| eprintln!("Keyboard flight: {e}"))
        .ok();
    let mut tilt_enabled = imu.is_some();
    let mut filter = Tilt::default();
    let mut last_stick = None;
    let mut samples = 0u64;
    let display = app.backend.display_info();
    println!(
        "Pixel Flight {}x{} {:?}, DRM buffers=1, BMI270={tilt_enabled}",
        display.width, display.height, display.format
    );
    app.render().map_err(|e| format!("first render: {e:?}"))?;
    if std::env::var("PIXEL_FLIGHT_NO_AUDIO").as_deref() != Ok("1") {
        match Audio::open(game.clone(), limit.is_some()) {
            Ok(audio) => {
                app.add_plugin(audio);
            }
            Err(e) => eprintln!("Audio unavailable: {e}"),
        }
    }
    let start = Instant::now();
    let cpu_start = super::cpu_seconds();
    let mut previous = start;
    while limit.is_none_or(|duration| start.elapsed() < duration) {
        let now = Instant::now();
        if keys.toggle.replace(false) {
            tilt_enabled = !tilt_enabled && imu.is_some();
            filter = Tilt::default();
        }
        if keys.center.replace(false) {
            filter = Tilt::default();
        }
        let mut stick = None;
        if let Some(sensor) = imu.as_ref().filter(|_| tilt_enabled) {
            match sensor.read() {
                Ok((accel, gyro)) => {
                    samples += 1;
                    stick = Some(filter.update(accel, gyro, (now - previous).as_secs_f32()));
                }
                Err(e) => {
                    eprintln!("BMI270 read failed; keyboard active: {e}");
                    imu = None;
                    tilt_enabled = false;
                }
            }
        }
        if stick != last_stick {
            game.set_stick(stick.map(|axes| axes.map(|v| Fixed::from_ratio(v, 256))));
            last_stick = stick;
        }
        previous = now;
        if app.tick() {
            break;
        }
        // Drain key-up events before deciding whether the deadline was reached.
        let mut exit = keys.exit.get();
        let (fill, lift, done) = exit.sample(Instant::now());
        keys.exit.set(exit);
        let strip = (
            (fill * TRACK as f32).round() as i32,
            170 - ((1.0 - (1.0 - lift).powi(2)) * (HEIGHT + 5) as f32).round() as i32,
        );
        if strip != last_strip {
            hud.place(strip.0, strip.1);
            last_strip = strip;
        }
        if done {
            break;
        }
        std::thread::sleep(Duration::from_secs_f64(1.0 / 30.0).saturating_sub(now.elapsed()));
    }
    let seconds = start.elapsed().as_secs_f64();
    if limit.is_some() {
        let (kills, cannon, missiles, hull) = game.sortie();
        println!("kills={kills} cannon={cannon} missiles={missiles} hull={hull}");
        let cpu_pct = (super::cpu_seconds() - cpu_start) * 100.0 / seconds;
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        println!(
            "cpu_pct={cpu_pct:.2} {}",
            status
                .lines()
                .find(|l| l.starts_with("VmHWM:"))
                .unwrap_or("")
        );
    }
    println!(
        "frames={} wall_s={seconds:.3} fps={:.2} failed={} imu_samples={samples}",
        frames.count.get(),
        frames.count.get() as f64 / seconds,
        frames.failures.get()
    );
    Ok(())
}
