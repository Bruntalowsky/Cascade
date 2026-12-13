use std::collections::HashMap;
use std::time::Duration;

use midi_file::{MidiFile, MidiNote};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::context::Context;
pub use cascade_core::config::Hand;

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

/// Identity of a note for the keyboard lookup (SPEC_SEPARATEUR §8):
/// (track_id, channel, key, start).
pub type NoteKey = (usize, u8, u8, Duration);

/// A dynamic hands split: from `start` (inclusive) until the next split,
/// notes with `pitch` below the cutoff are Left, others are Right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandSplit {
    pub start: Duration,
    pub pitch: u8,
}

/// Serde helper: `Duration` ↔ integer milliseconds (not natively serializable).
mod serde_duration_ms {
    use std::time::Duration;

    use super::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u64(d.as_millis() as u64)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Duration, D::Error> {
        Ok(Duration::from_millis(u64::deserialize(d)?))
    }
}

/// A loop section: [start, end] bounds (SPEC §sections).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    #[serde(with = "serde_duration_ms")]
    pub start: Duration,
    #[serde(with = "serde_duration_ms")]
    pub end: Duration,
}

/// Sidecar payload `<stem>.cascade.json` : the sections of one song.
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct SectionFile {
    #[serde(default)]
    pub sections: Vec<Section>,
}

/// Loop sections, sorted by `start`, without overlap.
#[derive(Default, Debug, Clone)]
pub struct Sections {
    list: Vec<Section>,
}

impl Sections {
    pub fn as_slice(&self) -> &[Section] {
        &self.list
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// Adds a section [start, end]; no-op if empty. Removes any existing
    /// section that overlaps it, keeps the non-overlapping ones, re-sorts.
    pub fn add(&mut self, start: Duration, end: Duration) {
        if end <= start {
            return;
        }
        self.list.retain(|s| s.end <= start || s.start >= end);
        self.list.push(Section { start, end });
        self.list.sort_by_key(|s| s.start);
    }

    pub fn remove_at(&mut self, start: Duration) {
        self.list.retain(|s| s.start != start);
    }

    /// The section covering `t`, if any.
    #[cfg(test)]
    pub fn at(&self, t: Duration) -> Option<&Section> {
        self.list.iter().find(|s| s.start <= t && t < s.end)
    }

    /// Section visible in [view_start, view_end]: the one with the largest
    /// overlap, and only if it occupies more than 50% of the view.
    #[cfg(test)]
    pub fn visible(&self, view_start: Duration, view_end: Duration) -> Option<&Section> {
        let view = view_end - view_start;
        if view.is_zero() {
            return None;
        }
        let mut best: Option<(&Section, Duration)> = None;
        for s in &self.list {
            let lo = s.start.max(view_start);
            let hi = s.end.min(view_end);
            if hi <= lo {
                continue;
            }
            let overlap = hi - lo;
            if best.map(|(_, o)| overlap > o).unwrap_or(true) {
                best = Some((s, overlap));
            }
        }
        best.filter(|(_, o)| *o * 2 > view).map(|(s, _)| s)
    }

    /// Section with the largest overlap with [view_start, view_end], no
    /// majority threshold. Used by « ✕ » : with several adjacent sections
    /// none may reach 50% of the view, but the most visible one is deleted.
    pub fn most_visible(&self, view_start: Duration, view_end: Duration) -> Option<&Section> {
        let mut best: Option<(&Section, Duration)> = None;
        for s in &self.list {
            let lo = s.start.max(view_start);
            let hi = s.end.min(view_end);
            if hi <= lo {
                continue;
            }
            let overlap = hi - lo;
            if best.map(|(_, o)| overlap > o).unwrap_or(true) {
                best = Some((s, overlap));
            }
        }
        best.map(|(s, _)| s)
    }
}

#[derive(Default, Debug, Clone)]
pub struct SongConfig {
    pub tracks: Box<[TrackConfig]>,
    /// Pitch of the hands separator (default: C4).
    pub hand_separator: u8,
    /// Per-note hand overrides, keyed by index in the sorted note list.
    pub hand_overrides: HashMap<usize, Hand>,
    /// Dynamic splits, always sorted by `start`, without duplicate starts.
    pub hand_splits: Vec<HandSplit>,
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
            hand_splits: Vec::new(),
        }
    }

    /// The split active at `start`: the last split whose start is <= `start`.
    fn active_split(&self, start: Duration) -> Option<&HandSplit> {
        let pos = self.hand_splits.partition_point(|s| s.start <= start);
        self.hand_splits.get(pos.wrapping_sub(1))
    }

    /// Hand forced by the split active at `start`, if any (pitch < cutoff = Left).
    pub fn split_hand(&self, start: Duration, pitch: u8) -> Option<Hand> {
        self.active_split(start).map(|s| {
            if pitch < s.pitch {
                Hand::Left
            } else {
                Hand::Right
            }
        })
    }

    /// Hand assigned to a MIDI track (Both = unassigned, per-track color).
    fn track_hand(&self, track_id: usize) -> Hand {
        self.tracks
            .iter()
            .find(|t| t.track_id == track_id)
            .map(|t| t.hand)
            .unwrap_or(Hand::Both)
    }

    /// Single source of truth (SPEC_SEPARATEUR §2):
    /// manual override > active split > track assignment.
    pub fn effective_hand(&self, idx: usize, note: &MidiNote) -> Hand {
        if let Some(hand) = self.hand_overrides.get(&idx) {
            return *hand;
        }
        if let Some(hand) = self.split_hand(note.start, note.note) {
            return hand;
        }
        self.track_hand(note.track_id)
    }

    /// One effective hand per index, in the order of the sorted note list.
    pub fn effective_hands(&self, notes: &[MidiNote]) -> Vec<Hand> {
        notes
            .iter()
            .enumerate()
            .map(|(idx, note)| self.effective_hand(idx, note))
            .collect()
    }

    /// Note identity → effective hand map for the keyboard (SPEC §8).
    /// If two notes share the same key, the first one wins.
    pub fn hand_lookup(&self, notes: &[MidiNote]) -> HashMap<NoteKey, Hand> {
        let mut map = HashMap::new();
        for (idx, note) in notes.iter().enumerate() {
            let key: NoteKey = (note.track_id, note.channel, note.note, note.start);
            map.entry(key).or_insert_with(|| self.effective_hand(idx, note));
        }
        map
    }

    /// Adds a split at `start` (cutoff = active split's pitch, else `hand_separator`).
    /// No-op if a split already exists at `start`; the list stays sorted.
    pub fn add_split(&mut self, start: Duration) {
        if self.hand_splits.iter().any(|s| s.start == start) {
            return;
        }
        let pitch = self
            .active_split(start)
            .map(|s| s.pitch)
            .unwrap_or(self.hand_separator);
        let pos = self.hand_splits.partition_point(|s| s.start <= start);
        self.hand_splits.insert(pos, HandSplit { start, pitch });
    }

    pub fn set_split_pitch(&mut self, start: Duration, pitch: u8) {
        if let Some(split) = self.hand_splits.iter_mut().find(|s| s.start == start) {
            split.pitch = pitch;
        }
    }

    pub fn remove_split_at(&mut self, start: Duration) {
        self.hand_splits.retain(|s| s.start != start);
    }

}

#[derive(Debug, Clone)]
pub struct Song {
    pub file: midi_file::MidiFile,
    pub config: SongConfig,
    /// Chords deduced per measure window (computed at load).
    pub chords: Vec<crate::chords::ChordSpan>,
}

impl Song {
    pub fn new(file: midi_file::MidiFile) -> Self {
        let config = SongConfig::new(&file);
        let chords = crate::chords::deduce_chords(&file);
        Self { file, config, chords }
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

    /// Supprime définitivement la piste `track_id` du fichier MIDI (réécriture
    /// du fichier, backup `.bak` conservé) et recharge la chanson — la config
    /// (mains, visibilité, lecture) est reconstruite sur les pistes restantes.
    /// Les ids des pistes suivantes baissent d'un après le rechargement.
    pub fn remove_track(&self, track_id: usize) -> Result<Self, String> {
        let src = self
            .file
            .path
            .clone()
            .ok_or_else(|| "suppression impossible: aucun chemin source".to_string())?;
        self.file
            .delete_track(&src, track_id)
            .map_err(|e| format!("suppression de piste impossible: {e}"))?;
        let reloaded = midi_file::MidiFile::new(&src)?;
        Ok(Self::new(reloaded))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> SongConfig {
        SongConfig {
            tracks: Box::new([
                TrackConfig {
                    track_id: 0,
                    player: PlayerConfig::Auto,
                    visible: true,
                    hand: Hand::Right,
                },
                TrackConfig {
                    track_id: 1,
                    player: PlayerConfig::Auto,
                    visible: true,
                    hand: Hand::Left,
                },
            ]),
            hand_separator: 60,
            hand_overrides: HashMap::new(),
            hand_splits: Vec::new(),
        }
    }

    fn note_at(start: u64, pitch: u8, track_id: usize) -> MidiNote {
        MidiNote {
            start: Duration::from_secs(start),
            end: Duration::from_secs(start + 1),
            duration: Duration::from_secs(1),
            note: pitch,
            velocity: 100,
            channel: 0,
            track_id,
            track_color_id: 0,
        }
    }

    #[test]
    fn no_split_uses_track_hand() {
        let config = test_config();
        assert_eq!(config.effective_hand(0, &note_at(1, 50, 0)), Hand::Right);
        assert_eq!(config.effective_hand(1, &note_at(1, 70, 1)), Hand::Left);
        assert_eq!(
            config.effective_hands(&[note_at(1, 50, 0), note_at(1, 70, 1)]),
            vec![Hand::Right, Hand::Left]
        );
    }

    #[test]
    fn split_hand_by_pitch() {
        let mut config = test_config();
        config.add_split(Duration::from_secs(2));
        // Note before the split keeps the track hand.
        assert_eq!(config.effective_hand(0, &note_at(1, 59, 0)), Hand::Right);
        // Note exactly at the split belongs to it (SPEC §7).
        assert_eq!(config.effective_hand(1, &note_at(2, 59, 0)), Hand::Left);
        assert_eq!(config.effective_hand(2, &note_at(2, 60, 0)), Hand::Right);
    }

    #[test]
    fn later_split_overrides_earlier() {
        let mut config = test_config();
        config.add_split(Duration::from_secs(2));
        config.add_split(Duration::from_secs(5));
        config.set_split_pitch(Duration::from_secs(5), 48);
        // After the second split, cutoff is 48: pitch 50 goes Right.
        assert_eq!(config.effective_hand(0, &note_at(6, 50, 1)), Hand::Right);
        assert_eq!(config.effective_hand(1, &note_at(6, 47, 1)), Hand::Left);
    }

    #[test]
    fn override_beats_split() {
        let mut config = test_config();
        config.add_split(Duration::from_secs(2));
        config
            .hand_overrides
            .insert(0, Hand::Both);
        assert_eq!(config.effective_hand(0, &note_at(2, 59, 0)), Hand::Both);
    }

    #[test]
    fn add_split_keeps_sorted_no_duplicates() {
        let mut config = test_config();
        config.add_split(Duration::from_secs(5));
        config.add_split(Duration::from_secs(2));
        config.add_split(Duration::from_secs(5)); // duplicate: no-op
        let starts: Vec<Duration> = config.hand_splits.iter().map(|s| s.start).collect();
        assert_eq!(starts, vec![Duration::from_secs(2), Duration::from_secs(5)]);
        let mut sorted = starts.clone();
        sorted.sort();
        assert_eq!(starts, sorted);
    }

    #[test]
    fn new_split_inherits_active_cutoff() {
        let mut config = test_config();
        config.add_split(Duration::from_secs(2));
        config.set_split_pitch(Duration::from_secs(2), 50);
        config.add_split(Duration::from_secs(5));
        assert_eq!(config.hand_splits[1].pitch, 50);
    }

    #[test]
    fn remove_split_restores_track_hand() {
        let mut config = test_config();
        config.add_split(Duration::from_secs(2));
        config.remove_split_at(Duration::from_secs(2));
        assert!(config.hand_splits.is_empty());
        assert_eq!(config.effective_hand(0, &note_at(3, 59, 0)), Hand::Right);
    }

    #[test]
    fn cancel_restores_initial_state() {
        // Simulates "Annuler": snapshot at mode entry, restore on exit.
        let mut config = test_config();
        config
            .hand_overrides
            .insert(3, Hand::Right);
        let snapshot = (config.hand_splits.clone(), config.hand_overrides.clone());

        config.add_split(Duration::from_secs(2));
        config.add_split(Duration::from_secs(5));
        config.hand_overrides.insert(7, Hand::Left);
        config.hand_overrides.remove(&3);

        (config.hand_splits, config.hand_overrides) = snapshot;
        assert_eq!(config.hand_splits, vec![]);
        assert_eq!(config.hand_overrides.get(&3), Some(&Hand::Right));
        assert_eq!(config.hand_overrides.len(), 1);
    }

    #[test]
    fn section_add_sorted_and_merged() {
        let mut sections = Sections::default();
        sections.add(Duration::from_secs(10), Duration::from_secs(20));
        sections.add(Duration::from_secs(0), Duration::from_secs(5));
        assert_eq!(
            sections.as_slice(),
            &[
                Section { start: Duration::from_secs(0), end: Duration::from_secs(5) },
                Section { start: Duration::from_secs(10), end: Duration::from_secs(20) },
            ]
        );
        // Overlap: later section trimmed to the new end.
        sections.add(Duration::from_secs(12), Duration::from_secs(18));
        assert_eq!(
            sections.as_slice().last(),
            Some(&Section { start: Duration::from_secs(12), end: Duration::from_secs(18) })
        );
        // Empty section: no-op.
        sections.add(Duration::from_secs(30), Duration::from_secs(30));
        assert_eq!(sections.as_slice().len(), 2);
    }

    #[test]
    fn section_remove_and_at() {
        let mut sections = Sections::default();
        sections.add(Duration::from_secs(5), Duration::from_secs(10));
        sections.add(Duration::from_secs(20), Duration::from_secs(30));
        assert_eq!(
            sections.at(Duration::from_secs(7)),
            Some(&Section { start: Duration::from_secs(5), end: Duration::from_secs(10) })
        );
        assert_eq!(sections.at(Duration::from_secs(15)), None);
        sections.remove_at(Duration::from_secs(5));
        assert_eq!(sections.as_slice().len(), 1);
        assert_eq!(sections.as_slice()[0].start, Duration::from_secs(20));
    }

    #[test]
    fn section_visible_majority_rule() {
        let mut sections = Sections::default();
        sections.add(Duration::from_secs(0), Duration::from_secs(10));
        sections.add(Duration::from_secs(20), Duration::from_secs(30));

        // View [0, 20]: section 1 overlaps 10/20 = 50% exactly → not majority → None.
        assert_eq!(sections.visible(Duration::from_secs(0), Duration::from_secs(20)), None);
        // View [0, 19]: section 1 overlaps 10/19 > 50% → section 1.
        let v = sections.visible(Duration::from_secs(0), Duration::from_secs(19)).unwrap();
        assert_eq!(v.start, Duration::from_secs(0));
        // View [10, 30]: section 2 overlaps 10/20 = 50% → None.
        assert_eq!(sections.visible(Duration::from_secs(10), Duration::from_secs(30)), None);
        // View [15, 30]: section 2 overlaps 15/15 = 100% → section 2.
        let v = sections.visible(Duration::from_secs(15), Duration::from_secs(30)).unwrap();
        assert_eq!(v.start, Duration::from_secs(20));
    }

    #[test]
    fn section_file_roundtrip() {
        let file = SectionFile {
            sections: vec![
                Section {
                    start: Duration::from_millis(1234),
                    end: Duration::from_millis(9876),
                },
                Section {
                    start: Duration::from_secs(60),
                    end: Duration::from_secs(90),
                },
            ],
        };
        let json = serde_json::to_string(&file).unwrap();
        let back: SectionFile = serde_json::from_str(&json).unwrap();
        assert_eq!(back.sections, file.sections);
    }

    #[test]
    fn section_file_empty_and_defaults() {
        let file: SectionFile = serde_json::from_str(r#"{"sections":[]}"#).unwrap();
        assert!(file.sections.is_empty());
        // `sections` manquant → vide (fichier partiel).
        let file: SectionFile = serde_json::from_str(r#"{}"#).unwrap();
        assert!(file.sections.is_empty());
    }
}
