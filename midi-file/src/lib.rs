mod file;
pub mod playback;
pub mod program_track;
pub mod save;
pub mod tempo_track;
mod track;

pub use file::*;
pub use midly;
pub use playback::*;
pub use track::*;

pub static INSTRUMENT_NAMES: [&str; 128] = [
    "Acoustic Grand Piano",
    "Bright Acoustic Piano",
    "Electric Grand Piano",
    "Honky-tonk Piano",
    "Electric Piano 1",
    "Electric Piano 2",
    "Harpsichord",
    "Clavi",
    "Celesta",
    "Glockenspiel",
    "Music Box",
    "Vibraphone",
    "Marimba",
    "Xylophone",
    "Tubular Bells",
    "Dulcimer",
    "Drawbar Organ",
    "Percussive Organ",
    "Rock Organ",
    "Church Organ",
    "Reed Organ",
    "Accordion",
    "Harmonica",
    "Tango Accordion",
    "Acoustic Guitar (nylon)",
    "Acoustic Guitar (steel)",
    "Electric Guitar (jazz)",
    "Electric Guitar (clean)",
    "Electric Guitar (muted)",
    "Overdriven Guitar",
    "Distortion Guitar",
    "Guitar harmonics",
    "Acoustic Bass",
    "Electric Bass (finger)",
    "Electric Bass (pick)",
    "Fretless Bass",
    "Slap Bass 1",
    "Slap Bass 2",
    "Synth Bass 1",
    "Synth Bass 2",
    "Violin",
    "Viola",
    "Cello",
    "Contrabass",
    "Tremolo Strings",
    "Pizzicato Strings",
    "Orchestral Harp",
    "Timpani",
    "String Ensemble 1",
    "String Ensemble 2",
    "SynthStrings 1",
    "SynthStrings 2",
    "Choir Aahs",
    "Voice Oohs",
    "Synth Voice",
    "Orchestra Hit",
    "Trumpet",
    "Trombone",
    "Tuba",
    "Muted Trumpet",
    "French Horn",
    "Brass Section",
    "SynthBrass 1",
    "SynthBrass 2",
    "Soprano Sax",
    "Alto Sax",
    "Tenor Sax",
    "Baritone Sax",
    "Oboe",
    "English Horn",
    "Bassoon",
    "Clarinet",
    "Piccolo",
    "Flute",
    "Recorder",
    "Pan Flute",
    "Blown Bottle",
    "Shakuhachi",
    "Whistle",
    "Ocarina",
    "Lead 1 (square)",
    "Lead 2 (sawtooth)",
    "Lead 3 (calliope)",
    "Lead 4 (chiff)",
    "Lead 5 (charang)",
    "Lead 6 (voice)",
    "Lead 7 (fifths)",
    "Lead 8 (bass + lead)",
    "Pad 1 (new age)",
    "Pad 2 (warm)",
    "Pad 3 (polysynth)",
    "Pad 4 (choir)",
    "Pad 5 (bowed)",
    "Pad 6 (metallic)",
    "Pad 7 (halo)",
    "Pad 8 (sweep)",
    "FX 1 (rain)",
    "FX 2 (soundtrack)",
    "FX 3 (crystal)",
    "FX 4 (atmosphere)",
    "FX 5 (brightness)",
    "FX 6 (goblins)",
    "FX 7 (echoes)",
    "FX 8 (sci-fi)",
    "Sitar",
    "Banjo",
    "Shamisen",
    "Koto",
    "Kalimba",
    "Bag pipe",
    "Fiddle",
    "Shanai",
    "Tinkle Bell",
    "Agogo",
    "Steel Drums",
    "Woodblock",
    "Taiko Drum",
    "Melodic Tom",
    "Synth Drum",
    "Reverse Cymbal",
    "Guitar Fret Noise",
    "Breath Noise",
    "Seashore",
    "Bird Tweet",
    "Telephone Ring",
    "Helicopter",
    "Applause",
    "Gunshot",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load() {
        let _midi = MidiFile::new("../test.mid").unwrap();
    }

    #[test]
    fn time_signature_from_file() {
        // test.mid déclare une signature 4/2 → bien extraite.
        let midi = MidiFile::new("../test.mid").unwrap();
        assert_eq!(midi.time_signature, (4, 2));
    }

    #[test]
    fn time_signature_defaults_to_4_4_when_absent() {
        use midly::{Format, MetaMessage, Smf, Timing, TrackEvent, TrackEventKind};
        use midly::num::{u15, u24, u28, u4};
        // Fichier minimal, sans TimeSignature → défaut 4/4.
        let smf = Smf {
            header: midly::Header::new(Format::SingleTrack, Timing::Metrical(u15::new(480))),
            tracks: vec![vec![
                TrackEvent {
                    delta: u28::new(0),
                    kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::new(500_000))),
                },
                TrackEvent {
                    delta: u28::new(0),
                    kind: TrackEventKind::Midi {
                        channel: u4::new(0),
                        message: midly::MidiMessage::NoteOn {
                            key: 60.into(),
                            vel: 100.into(),
                        },
                    },
                },
                TrackEvent {
                    delta: u28::new(480),
                    kind: TrackEventKind::Midi {
                        channel: u4::new(0),
                        message: midly::MidiMessage::NoteOff {
                            key: 60.into(),
                            vel: 0.into(),
                        },
                    },
                },
            ]],
        };
        let midi = MidiFile::from_smf("no-sig", &smf).unwrap();
        assert_eq!(midi.time_signature, (4, 4));
    }

    #[test]
    fn delete_track_removes_track_and_preserves_others() {
        use midly::{Format, MetaMessage, Smf, Timing, TrackEvent, TrackEventKind};
        use midly::num::{u15, u24, u28, u4};

        let note_track = |key: u8| vec![
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Midi {
                    channel: u4::new(0),
                    message: midly::MidiMessage::NoteOn {
                        key: key.into(),
                        vel: 100.into(),
                    },
                },
            },
            TrackEvent {
                delta: u28::new(480),
                kind: TrackEventKind::Midi {
                    channel: u4::new(0),
                    message: midly::MidiMessage::NoteOff {
                        key: key.into(),
                        vel: 0.into(),
                    },
                },
            },
        ];

        let smf = Smf {
            header: midly::Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
            tracks: vec![
                vec![TrackEvent {
                    delta: u28::new(0),
                    kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::new(500_000))),
                }],
                note_track(60),
                note_track(72),
            ],
        };

        let dir =
            std::env::temp_dir().join(format!("neothesia_midi_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("delete_track_test.mid");
        if path.exists() {
            std::fs::remove_file(&path).unwrap();
        }

        smf.write_std(std::fs::File::create(&path).unwrap()).unwrap();

        let file = MidiFile::new(&path).unwrap();
        assert_eq!(file.tracks.len(), 3);

        file.delete_track(&path, 1).unwrap();

        let reloaded = MidiFile::new(&path).unwrap();
        assert_eq!(reloaded.tracks.len(), 2);
        let notes: Vec<u8> = reloaded
            .tracks
            .iter()
            .flat_map(|t| t.notes.iter().map(|n| n.note))
            .collect();
        assert!(notes.contains(&72), "la piste restante garde ses notes");
        assert!(!notes.contains(&60), "les notes de la piste supprimée sont parties");
    }
}
