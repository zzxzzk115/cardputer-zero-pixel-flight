use mirui::app::plugin::Plugin;
use mirui::ecs::World;
use mirui::input::event::input::PhysicalKey;
use mirui::prelude::{App, RendererFactory, Surface};
use mirui::surface::InputEvent;
use mirui_pixel_flight::FlightModelHandle;
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};

const MUSIC: &[u8] = include_bytes!("../../assets/pixel-flight/go-no-vocal.ulaw");
const VIEW: &[u8] = include_bytes!("../../assets/pixel-flight/view.ulaw");
const RATE: i32 = 24_000;

// G.711 μ-law to signed PCM. One lookup per sample, with no codec state.
const LINEAR: [i16; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let b = !(i as u8);
        let value = (((((b & 15) as i32) << 3) + 132) << ((b >> 4) & 7)) - 132;
        table[i] = if b & 128 != 0 { -value } else { value } as i16;
        i += 1;
    }
    table
};

#[derive(Default)]
struct Mixer {
    music_at: usize,
    effect: &'static [u8],
    loops: u32,
    view_cues: u32,
}

impl AudioCallback for Mixer {
    type Channel = i16;

    fn callback(&mut self, output: &mut [i16]) {
        let mut remaining = &mut output[..];
        while !remaining.is_empty() {
            let take = remaining.len().min(MUSIC.len() - self.music_at);
            let (chunk, tail) = remaining.split_at_mut(take);
            for (out, &code) in chunk.iter_mut().zip(&MUSIC[self.music_at..]) {
                *out = LINEAR[code as usize];
            }
            remaining = tail;
            self.music_at += take;
            if self.music_at == MUSIC.len() {
                self.music_at = 0;
                self.loops += 1;
            }
        }
        let take = output.len().min(self.effect.len());
        for (out, &code) in output.iter_mut().zip(&self.effect[..take]) {
            *out = out.saturating_add(LINEAR[code as usize]);
        }
        self.effect = &self.effect[take..];
    }
}

pub(super) struct Audio {
    device: AudioDevice<Mixer>,
    game: FlightModelHandle,
    report_on_exit: bool,
    muted: bool,
}

impl Audio {
    pub fn open(game: FlightModelHandle, report_on_exit: bool) -> Result<Self, String> {
        // On the Zero this avoids the PulseAudio compatibility server. An explicit
        // SDL_AUDIODRIVER in the environment still takes precedence.
        sdl2::hint::set_with_priority(
            "SDL_AUDIODRIVER",
            "pipewire,pulseaudio,alsa",
            &sdl2::hint::Hint::Default,
        );
        sdl2::hint::set("SDL_AUDIO_DEVICE_APP_NAME", "Pixel Flight");
        let sdl = sdl2::init()?;
        let audio = sdl.audio()?;
        let desired = AudioSpecDesired {
            freq: Some(RATE),
            channels: Some(1),
            samples: Some(512),
        };
        let device = audio.open_playback(None, &desired, |_| Mixer::default())?;
        println!(
            "audio={} {} Hz mono, {} samples",
            audio.current_audio_driver(),
            device.spec().freq,
            device.spec().samples
        );
        device.resume();
        Ok(Self {
            device,
            game,
            report_on_exit,
            muted: false,
        })
    }

    fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if self.muted {
            self.device.pause();
            self.device.lock().effect = &[];
        } else {
            self.device.resume();
        }
    }
}

impl<B: Surface, F: RendererFactory<B>> Plugin<B, F> for Audio {
    fn build(&mut self, _: &mut App<B, F>) {}

    fn on_event(&mut self, _: &mut World, event: &InputEvent) -> bool {
        let InputEvent::Key {
            physical: Some(key),
            pressed: true,
            repeat,
            ..
        } = event
        else {
            return false;
        };
        if *repeat == Some(true) {
            return false;
        }
        match key {
            PhysicalKey::Space => {
                let previous = self.game.view();
                self.game.key(PhysicalKey::Space, true, false);
                if self.game.view() != previous && !self.muted {
                    let mut mixer = self.device.lock();
                    mixer.effect = VIEW;
                    mixer.view_cues += 1;
                }
            }
            PhysicalKey::KeyM => self.toggle_mute(),
            _ => return false,
        }
        true
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        if self.report_on_exit {
            let mixer = self.device.lock();
            println!(
                "audio_loops={} audio_loop_sample={} space_view_sfx={}",
                mixer.loops, mixer.music_at, mixer.view_cues
            );
        }
    }
}
