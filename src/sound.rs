// Note: This sound system is heavily based off of the sound system from the game Untitled Maze Game (also heavily modified)
const LEFT_EAR: [f32; 3] = [1.0, 0.0, 0.0];
const RIGHT_EAR: [f32; 3] = [-1.0, 0.0, 0.0];

use glam::{Quat, Vec3};

use rodio::{
    SpatialPlayer,
    DeviceSinkBuilder, MixerDeviceSink, Player, Source,
};
use std::borrow::Cow;
use std::io::Cursor;

#[derive(Clone)]
pub struct Sound {
    pub audio: Cow<'static, [u8]>,
}

impl Sound {
    pub fn from_static(sound: &'static [u8]) -> Sound {
        Sound { audio: Cow::Borrowed(sound) }
    }

    pub fn from_bytes(sound: &[u8]) -> Sound {
        Sound { audio: Cow::Owned(sound.to_vec()) }
    }
}

pub struct SpatialSound {
    pub volume: f32,
    pub world_position: Vec3,
    pub controller: SpatialPlayer,
    pub id: u64,
}

impl SpatialSound {
    pub fn is_finished(&self) -> bool {
        self.controller.empty()
    }
}

pub struct SoundManager {
    pub playing_sounds: Vec<SpatialSound>,
    pub sink: MixerDeviceSink,
    pub player: Player,
    pub next_sound_id: u64,
}

impl SoundManager {
    pub fn new() -> SoundManager {
        let sink = DeviceSinkBuilder::open_default_sink()
            .expect("failed to open default audio device");

        let player = Player::connect_new(&sink.mixer());

        let playing_sounds = Vec::new();

        SoundManager {
            sink,
            player,
            playing_sounds,
            next_sound_id: 0,
        }
    }

    pub fn stop_all(&mut self) {
        for sound in &self.playing_sounds {
            sound.controller.stop();
        }

        self.playing_sounds.clear();
    }

    // Funny thing is this code came from my old game engine Vorex which sucked ASS!!!
    pub fn update_sounds(&mut self, head_position: Vec3, head_rotation: Quat, game_volume: f32) {
        self.playing_sounds.retain(|sound| !sound.is_finished());

        for sound in &mut self.playing_sounds {
            sound.controller.set_volume(sound.volume * game_volume);

            let hrot = head_rotation.normalize();

            // Position
            let dx = sound.world_position[0] - head_position.x; // I am honestly not sure why the world position of the sound doesnt use .x or .y or .z
            let dy = sound.world_position[1] - head_position.y;
            let dz = sound.world_position[2] - head_position.z;

            let local = hrot.inverse() * Vec3::new(dx, dy, dz);

            // Sadly this is half is almost completely different as this is a VR engine and not a flatscreen engine
            let rel_fwd = local.x;
            let rel_up = local.y;
            let rel_right = local.z;

            let sound_x = -rel_right;
            let sound_y = rel_up;
            let sound_z = rel_fwd;

            sound.controller.set_emitter_position([sound_x, sound_y, sound_z]);
        }
    }

    pub fn play_sound(&mut self, game_volume: f32, sound_volume: f32, sound: &Sound, position: Vec3, loop_sound: bool) -> Option<u64> {
        let cursor = Cursor::new(sound.audio.clone());

        let source = match rodio::Decoder::new(cursor) {
            Ok(source) => source,
            Err(_) => return None,
        };

        if source.channels().get() >= 2 {
            eprintln!("Audio has more than 1 channel. It should be mono.");
        }

        let spatial = SpatialPlayer::connect_new(
            &self.sink.mixer(),
            position.into(),
            LEFT_EAR,
            RIGHT_EAR,
        );

        spatial.set_volume(sound_volume * game_volume);

        // Wow this is a cool fucking engine its gonna make me shit my pants
        if loop_sound {
            spatial.append(source.repeat_infinite());
        }

        let sound_id = self.generate_sound_id();

        self.playing_sounds.push(SpatialSound {
            volume: sound_volume,
            controller: spatial,
            world_position: position,
            id: sound_id,
        });

        Some(sound_id)
    }

    fn generate_sound_id(&self) -> u64 {
        let mut sid = self.next_sound_id;

        loop {
            if !self.playing_sounds.iter().any(|sound| sound.id == sid) {
                return sid;
            }

            sid = sid.checked_add(1)
                .expect("No available IDs");
        }
    }
}
