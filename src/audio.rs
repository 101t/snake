use std::io::Cursor;
use std::time::Duration;

use rand::{thread_rng, Rng};
use rodio::buffer::SamplesBuffer;
use rodio::mixer::Mixer;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Source};

use crate::game::Sound;
use crate::settings::{Settings, MAX_VOLUME};

/// Leaves room for several sounds at once without distortion.
const HEADROOM: f32 = 0.6;

macro_rules! clips {
    ($($name:literal),+) => {
        vec![$(decode(include_bytes!(concat!("../assets/sounds/", $name, ".ogg")))),+]
    };
}

pub struct Audio {
    /// None when the computer has no sound output; the game then plays silently.
    output: Option<MixerDeviceSink>,
    clips: Clips,
}

struct Clips {
    nom: Vec<SamplesBuffer>,
    gulp: Vec<SamplesBuffer>,
    happy: Vec<SamplesBuffer>,
    burp: Vec<SamplesBuffer>,
    oops: Vec<SamplesBuffer>,
    snore: Vec<SamplesBuffer>,
    bump: Vec<SamplesBuffer>,
    rewind: Vec<SamplesBuffer>,
    ready: Vec<SamplesBuffer>,
    cheer: Vec<SamplesBuffer>,
    game_over: Vec<SamplesBuffer>,
    click: Vec<SamplesBuffer>,
}

fn decode(bytes: &'static [u8]) -> SamplesBuffer {
    let decoder = Decoder::new(Cursor::new(bytes)).expect("built-in sound is damaged");
    // Not `record()`: it returns an empty buffer for these files.
    SamplesBuffer::new(decoder.channels(), decoder.sample_rate(), decoder.collect::<Vec<_>>())
}

impl Clips {
    fn new() -> Clips {
        Clips {
            nom: clips!["nom_1", "nom_2", "nom_3", "nom_4"],
            gulp: clips!["gulp"],
            happy: clips!["happy_1", "happy_2", "happy_3"],
            burp: clips!["burp"],
            oops: clips!["oops"],
            snore: clips!["snore"],
            bump: clips!["bump"],
            rewind: clips!["rewind"],
            ready: clips!["ready"],
            cheer: clips!["cheer"],
            game_over: clips!["game_over"],
            click: clips!["click"],
        }
    }
}

impl Audio {
    pub fn new() -> Audio {
        let output = DeviceSinkBuilder::open_default_sink()
            .map(|mut sink| {
                sink.log_on_drop(false);
                sink
            })
            .map_err(|err| eprintln!("No sound output, playing silently: {err}"))
            .ok();
        Audio { output, clips: Clips::new() }
    }

    pub fn play(&self, sound: Sound, settings: &Settings) {
        let c = &self.clips;
        // Third value: Nomsi's own voice, as opposed to a game effect.
        let (clips, pitch, is_voice) = match sound {
            Sound::Nom(multiplier) => (&c.nom, 1.0 + 0.05 * (multiplier - 1) as f32, true),
            Sound::Gulp => (&c.gulp, 1.0, true),
            Sound::Happy => (&c.happy, 1.0, true),
            Sound::Burp => (&c.burp, 1.0, true),
            Sound::Oops => (&c.oops, 1.0, true),
            Sound::Snore => (&c.snore, 1.0, true),
            Sound::Bump => (&c.bump, 1.0, false),
            Sound::Rewind => (&c.rewind, 1.0, false),
            Sound::Ready => (&c.ready, 1.0, false),
            Sound::Cheer => (&c.cheer, 1.0, false),
            Sound::GameOver => (&c.game_over, 1.0, false),
            Sound::Click => (&c.click, 1.0, false),
        };
        let volume = volume(if is_voice { settings.voice } else { settings.effects }, settings.muted);
        let Some(output) = &self.output else { return };
        if volume == 0.0 {
            return;
        }
        let mut rng = thread_rng();
        // A slightly different pitch each time keeps repeated bites from sounding robotic.
        let wobble = if is_voice { rng.gen_range(0.95..1.05) } else { 1.0 };
        let delay = if sound == Sound::GameOver { 450 } else { 0 };
        let clip = clips[rng.gen_range(0..clips.len())].clone();
        add_to(output.mixer(), clip, pitch * wobble, volume, Duration::from_millis(delay));
    }
}

fn add_to(mixer: &Mixer, clip: SamplesBuffer, pitch: f32, volume: f32, delay: Duration) {
    mixer.add(clip.speed(pitch).amplify(volume).delay(delay));
}

/// Squared, because ears hear loudness on a curve.
fn volume(level: u8, muted: bool) -> f32 {
    if muted {
        return 0.0;
    }
    (level as f32 / MAX_VOLUME as f32).powi(2) * HEADROOM
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_sound_is_heard() {
        let c = Clips::new();
        let all = [
            c.nom, c.gulp, c.happy, c.burp, c.oops, c.snore, c.bump, c.rewind, c.ready, c.cheer,
            c.game_over, c.click,
        ];
        for (i, clip) in all.into_iter().flatten().enumerate() {
            // The same path as in the game, into a 48 kHz stereo output.
            let (mixer, heard) = rodio::mixer::mixer(2.try_into().unwrap(), 48_000.try_into().unwrap());
            add_to(&mixer, clip, 1.2, 0.6, Duration::from_millis(50));
            let peak = heard.take(48_000).map(|s| s.abs()).fold(0.0, f32::max);
            assert!(peak > 0.1, "sound number {i} is silent: {peak}");
        }
    }

    #[test]
    fn mute_and_zero_are_silent() {
        assert_eq!((volume(10, true), volume(0, false)), (0.0, 0.0));
        assert!(volume(5, false) < volume(10, false));
    }
}
