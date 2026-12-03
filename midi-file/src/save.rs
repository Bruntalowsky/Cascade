use std::{collections::HashMap, fs, io, path::Path};

use midly::{Format, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};

use crate::{MidiFile, MidiNote, tempo_track::TempoTrack};

impl MidiFile {
    /// Saves the file to `path`, moving each note to the destination track
    /// returned by `target` (`None` keeps the note on its original track).
    ///
    /// The source file is re-read from the path stored by `MidiFile::new`,
    /// so non-note events (tempo, program changes, ...) are preserved as-is.
    /// Note pairing follows the same rule as `MidiTrack::new`: a NoteOn
    /// (vel > 0) opens a note, a NoteOff or NoteOn (vel == 0) closes it.
    pub fn save_hands<P: AsRef<Path>>(
        &self,
        path: P,
        mut target: impl FnMut(&MidiNote) -> Option<usize>,
    ) -> io::Result<()> {
        let src = self
            .path
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no source path to re-read"))?;
        let data = fs::read(src)?;
        let smf = Smf::parse(&data).map_err(|e| {
            io::Error::new(io::ErrorKind::InvalidData, format!("midi parsing error: {e}"))
        })?;

        let u_per_quarter_note = match smf.header.timing {
            Timing::Metrical(t) => t.as_int(),
            Timing::Timecode(_, _) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "midi file with timecode timing, not supported",
                ))
            }
        };
        let tempo = TempoTrack::build(&smf.tracks, u_per_quarter_note);

        // Phase 1: pair notes in event order and decide their destination track.
        let mut moved: Vec<HashMap<usize, usize>> =
            smf.tracks.iter().map(|_| HashMap::new()).collect();
        for (track_id, events) in smf.tracks.iter().enumerate() {
            let mut pulses: u64 = 0;
            // key -> (note-on event index, note-on pulses, velocity, channel)
            let mut active: HashMap<u8, (usize, u64, u8, u8)> = HashMap::new();

            for (seq, event) in events.iter().enumerate() {
                pulses += event.delta.as_int() as u64;
                let TrackEventKind::Midi { channel, message } = &event.kind else {
                    continue;
                };

                let (is_on, key, vel) = match message {
                    MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                        (true, key.as_int(), vel.as_int())
                    }
                    MidiMessage::NoteOn { key, vel: _ } | MidiMessage::NoteOff { key, vel: _ } => {
                        (false, key.as_int(), 0)
                    }
                    _ => continue,
                };

                if is_on {
                    active.insert(key, (seq, pulses, vel, channel.as_int()));
                } else if let Some((on_seq, on_pulses, vel, on_channel)) = active.remove(&key) {
                    let note = MidiNote {
                        start: tempo.pulses_to_duration(on_pulses),
                        end: tempo.pulses_to_duration(pulses),
                        duration: tempo.pulses_to_duration(pulses)
                            - tempo.pulses_to_duration(on_pulses),
                        note: key,
                        velocity: vel,
                        channel: on_channel,
                        track_id,
                        track_color_id: 0,
                    };
                    if let Some(dest) = target(&note) {
                        moved[track_id].insert(on_seq, dest);
                        moved[track_id].insert(seq, dest);
                    }
                }
            }
        }

        // Phase 2: rebuild the track list with the redirected events.
        let max_dest = moved
            .iter()
            .flat_map(|m| m.values())
            .copied()
            .max()
            .unwrap_or(0);
        let n_tracks = smf.tracks.len().max(max_dest + 1);
        // (pulses, priority, original seq, kind) per destination track.
        let mut out: Vec<Vec<(u64, u8, usize, TrackEventKind)>> = vec![Vec::new(); n_tracks];

        for (track_id, events) in smf.tracks.iter().enumerate() {
            let mut pulses: u64 = 0;
            for (seq, event) in events.iter().enumerate() {
                pulses += event.delta.as_int() as u64;
                let dest = *moved[track_id].get(&seq).unwrap_or(&track_id);
                let priority = match &event.kind {
                    TrackEventKind::Meta { .. } | TrackEventKind::SysEx { .. } => 0,
                    TrackEventKind::Escape(_) => 2,
                    TrackEventKind::Midi { message, .. } => match message {
                        MidiMessage::NoteOff { .. } => 1,
                        MidiMessage::NoteOn { vel, .. } if vel.as_int() == 0 => 1,
                        MidiMessage::NoteOn { .. } => 3,
                        _ => 2,
                    },
                };
                out[dest]
                    .push((pulses, priority, seq, event.kind.clone()));
            }
        }

        let mut tracks: Vec<Vec<TrackEvent>> = Vec::with_capacity(n_tracks);
        for mut events in out {
            events.sort_by_key(|(pulses, priority, seq, _)| (*pulses, *priority, *seq));
            let mut prev = 0u64;
            tracks.push(
                events
                    .into_iter()
                    .map(|(pulses, _, _, kind)| {
                        let delta = (pulses - prev) as u32;
                        prev = pulses;
                        TrackEvent {
                            delta: delta.into(),
                            kind,
                        }
                    })
                    .collect(),
            );
        }

        let mut header = smf.header;
        if n_tracks > 1 {
            header.format = Format::Parallel;
        }

        let out_smf = Smf {
            header,
            tracks,
        };

        // Keep one backup of the original file (first save only).
        let bak_path = src.with_extension("bak");
        if !bak_path.exists() {
            fs::copy(src, &bak_path)?;
        }

        // Write to a temp file, then atomically replace the target.
        let dest = path.as_ref();
        let tmp_path = dest.with_extension("mid.tmp");
        out_smf.write_std(fs::File::create(&tmp_path)?)?;
        fs::rename(&tmp_path, dest)?;
        Ok(())
    }

    /// Removes `track_id` entirely (all its events) from the source file and
    /// rewrites it to `path`, reusing the `.bak` + `.tmp`+rename scheme of
    /// `save_hands`. Remaining tracks keep their events; their ids shift by
    /// one after the reload.
    pub fn delete_track<P: AsRef<Path>>(&self, path: P, track_id: usize) -> io::Result<()> {
        let src = self
            .path
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no source path to re-read"))?;
        let data = fs::read(src)?;
        let mut smf = Smf::parse(&data).map_err(|e| {
            io::Error::new(io::ErrorKind::InvalidData, format!("midi parsing error: {e}"))
        })?;

        if track_id >= smf.tracks.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("track_id {track_id} out of range ({} tracks)", smf.tracks.len()),
            ));
        }

        smf.tracks.remove(track_id);
        if smf.tracks.len() == 1 {
            smf.header.format = Format::SingleTrack;
        }

        // Keep one backup of the original file (first save only).
        let bak_path = src.with_extension("bak");
        if !bak_path.exists() {
            fs::copy(src, &bak_path)?;
        }

        // Write to a temp file, then atomically replace the target.
        let dest = path.as_ref();
        let tmp_path = dest.with_extension("mid.tmp");
        smf.write_std(fs::File::create(&tmp_path)?)?;
        fs::rename(&tmp_path, dest)?;
        Ok(())
    }
}
