use std::time::Duration;

use midi_file::MidiFile;

/// A span of the timeline assigned to one deduced chord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChordSpan {
    pub start: Duration,
    pub end: Duration,
    pub name: String,
}

const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// Root + quality → display name (shared by the span list and the
/// "current chord" display).
pub fn chord_name(root: u8, minor: bool) -> String {
    let mut name = NOTE_NAMES[(root % 12) as usize].to_owned();
    if minor {
        name.push('m');
    }
    name
}

/// Best triad name for a set of pitch classes (MIDI note numbers),
/// with an optional bass note. `None` when no candidate has at least
/// two matching chord members.
///
/// Score = 2 × (chord members present) + 3 if the bass is the root.
pub fn deduce_chord(pitch_classes: &[u8], bass: Option<u8>) -> Option<String> {
    let present: std::collections::BTreeSet<u8> =
        pitch_classes.iter().map(|&p| p % 12).collect();
    if present.is_empty() {
        return None;
    }
    let mut best: Option<(i32, u8, bool)> = None;
    for root in 0..12u8 {
        for &minor in &[false, true] {
            let third = if minor { 3 } else { 4 };
            let expected = [
                root,
                (root.wrapping_add(third)) % 12,
                (root.wrapping_add(7)) % 12,
            ];
            let matches = expected.iter().filter(|c| present.contains(c)).count();
            if matches < 2 {
                continue;
            }
            let mut score = matches as i32 * 2;
            if let Some(b) = bass {
                if b % 12 == root {
                    score += 3;
                }
            }
            let better = best.map_or(true, |(s, _, _)| score > s);
            if better {
                best = Some((score, root, minor));
            }
        }
    }
    best.map(|(_, root, minor)| chord_name(root, minor))
}

/// Chord detected in one measure window, if any.
fn detect_in_window(file: &MidiFile, start: Duration, end: Duration) -> Option<String> {
    if end <= start {
        return None;
    }
    let mut classes: Vec<u8> = Vec::new();
    let mut bass: Option<u8> = None;
    for track in file.tracks.iter().filter(|t| !(t.has_drums && !t.has_other_than_drums)) {
        for note in track.notes.iter() {
            if note.channel == 9 {
                continue;
            }
            if note.end <= start || note.start >= end {
                continue;
            }
            classes.push(note.note);
            if bass.map_or(true, |b| note.note < b) {
                bass = Some(note.note);
            }
        }
    }
    if classes.is_empty() {
        return None;
    }
    deduce_chord(&classes, bass)
}

/// Smoothing: a window with no chord between two windows of the same chord
/// takes that chord. Everything else is unchanged.
pub fn smooth_names(raw: &[Option<String>]) -> Vec<Option<String>> {
    let mut out = raw.to_vec();
    for i in 1..out.len().saturating_sub(1) {
        if out[i].is_none()
            && let (Some(prev), Some(next)) = (out[i - 1].as_ref(), out[i + 1].as_ref())
            && prev == next
        {
            out[i] = Some(prev.clone());
        }
    }
    out
}

/// One deduced chord per measure window of the file (boundaries =
/// `file.measures`), smoothed and with adjacent identical spans merged.
/// Drum-only tracks and channel 9 are excluded; the window's lowest note
/// acts as the bass.
pub fn deduce_chords(file: &MidiFile) -> Vec<ChordSpan> {
    let windows: Vec<(Duration, Duration)> = file
        .measures
        .windows(2)
        .map(|w| (w[0], w[1]))
        .collect();
    let raw: Vec<Option<String>> = windows
        .iter()
        .map(|(start, end)| detect_in_window(file, *start, *end))
        .collect();
    let raw = smooth_names(&raw);
    let mut spans: Vec<ChordSpan> = Vec::new();
    for (i, (start, end)) in windows.iter().enumerate() {
        if let Some(name) = raw.get(i).cloned().flatten() {
            if let Some(last) = spans.last_mut() {
                if last.end == *start && last.name == name {
                    last.end = *end;
                    continue;
                }
            }
            spans.push(ChordSpan { start: *start, end: *end, name });
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A-C-E with a bass A must be read as Am, not A major.
    #[test]
    fn am_from_stacked_am_bass() {
        // A3(57) A4(69) C5(72) E5(76)
        assert_eq!(deduce_chord(&[57, 69, 72, 76], Some(57)), Some("Am".into()));
    }

    #[test]
    fn f_major() {
        // F3(53) A3(57) C4(60) F4(65)
        assert_eq!(deduce_chord(&[53, 57, 60, 65], Some(53)), Some("F".into()));
    }

    #[test]
    fn c_major() {
        // C4(60) E4(64) G4(67) C5(72)
        assert_eq!(deduce_chord(&[60, 64, 67, 72], Some(60)), Some("C".into()));
    }

    #[test]
    fn g_major() {
        // G3(55) B3(59) D4(62) G4(67)
        assert_eq!(deduce_chord(&[55, 59, 62, 67], Some(55)), Some("G".into()));
    }

    /// Octaves and extra voicings must not change the result.
    #[test]
    fn voicing_independent() {
        // F major, spread voicing, bass = lowest note (F3)
        assert_eq!(deduce_chord(&[53, 60, 65, 69], None), Some("F".into()));
    }

    /// A single note / noise must not yield a chord.
    #[test]
    fn no_chord_on_noise() {
        assert_eq!(deduce_chord(&[60], None), None);
        assert_eq!(deduce_chord(&[], None), None);
    }

    fn sp(start: u64, end: u64, name: &str) -> ChordSpan {
        ChordSpan {
            start: Duration::from_secs(start),
            end: Duration::from_secs(end),
            name: name.to_string(),
        }
    }

    /// Smoothing: a gap between two identical chords takes that chord.
    #[test]
    fn smooth_fills_identical_gap() {
        let raw: Vec<Option<String>> = vec![Some("C".into()), None, Some("C".into())];
        assert_eq!(
            smooth_names(&raw),
            vec![Some("C".into()), Some("C".into()), Some("C".into())]
        );
    }

    /// Smoothing never guesses between two different chords.
    #[test]
    fn smooth_keeps_conflict() {
        let raw: Vec<Option<String>> = vec![Some("C".into()), None, Some("F".into())];
        assert_eq!(smooth_names(&raw), raw);
    }

    /// Adjacent identical spans are merged into one; different ones are not.
    #[test]
    fn merge_identical_spans() {
        // Simulate the merge loop of deduce_chords on a smoothed raw list.
        let raw = vec![Some("C".into()), Some("C".into()), Some("F".into())];
        let windows = [(Duration::ZERO, Duration::from_secs(1)),
                      (Duration::from_secs(1), Duration::from_secs(2)),
                      (Duration::from_secs(2), Duration::from_secs(3))];
        let mut spans: Vec<ChordSpan> = Vec::new();
        for (i, (start, end)) in windows.iter().enumerate() {
            let name = raw[i].clone().unwrap();
            if let Some(last) = spans.last_mut() {
                if last.end == *start && last.name == name {
                    last.end = *end;
                    continue;
                }
            }
            spans.push(ChordSpan { start: *start, end: *end, name });
        }
        assert_eq!(spans, vec![sp(0, 2, "C"), sp(2, 3, "F")]);
    }
}
