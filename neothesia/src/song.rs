use std::collections::HashMap;

use midi_file::MidiFile;

use crate::context::Context;
pub use neothesia_core::config::Hand;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum PlayerConfig {
    Mute,
    Auto,
    Human,
}

#[derive(Debug, Clone)]
pub struct TrackConfig {
    pub track_id: usize,
    pub player: PlayerConfig,
    pub visible: bool,
    /// Hand assignment (Synthesia-style). `Both` keeps the per-track color.
    pub hand: Hand,
}

#[derive(Default, Debug, Clone)]
pub struct SongConfig {
    pub tracks: Box<[TrackConfig]>,
    /// Pitch of the hands separator (default: C4).
    pub hand_separator: u8,
    /// Per-note hand overrides, keyed by index in the sorted note list.
    pub hand_overrides: HashMap<usize, Hand>,
}

impl SongConfig {
    fn new(file: &MidiFile) -> Self {
        // Hands follow the MIDI *musical* tracks (see MidiFile::musical_track_ids),
        // in file order: first = right hand, second = left hand, the rest are
        // unassigned (Both). A file whose notes live on a single track (even
        // if it is not track 0) therefore plays as the right hand, leaving the
        // left hand free to be assigned while editing.
        let musical = file.musical_track_ids();
        let tracks: Vec<_> = file
            .tracks
            .iter()
            .map(|t| {
                let is_drums = t.has_drums && !t.has_other_than_drums;
                let hand = match musical.iter().position(|id| *id == t.track_id) {
                    Some(0) => Hand::Right,
                    Some(1) => Hand::Left,
                    _ => Hand::Both,
                };
                TrackConfig {
                    track_id: t.track_id,
                    player: PlayerConfig::Auto,
                    visible: !is_drums,
                    hand,
                }
            })
            .collect();
        Self {
            tracks: tracks.into(),
            hand_separator: 60,
            hand_overrides: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Song {
    pub file: midi_file::MidiFile,
    pub config: SongConfig,
}

impl Song {
    pub fn new(file: midi_file::MidiFile) -> Self {
        let config = SongConfig::new(&file);
        Self { file, config }
    }

    pub fn from_env(ctx: &Context) -> Option<Self> {
        let args: Vec<String> = std::env::args().collect();
        let midi_file = if args.len() > 1 {
            midi_file::MidiFile::new(&args[1]).ok()
        } else if let Some(last) = ctx.config.last_opened_song() {
            midi_file::MidiFile::new(last).ok()
        } else {
            None
        };

        Some(Self::new(midi_file?))
    }
}
