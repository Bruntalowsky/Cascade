# INDEX — dossier REVIEW (Accords déduits par mesure)

- `PROBLEME.md` — énoncé du problème, étape, tentatives, hypothèses, question.
- `INDEX.md` — ce fichier.
- `diff.patch` — `git diff HEAD~1` (commit `e01b558`), sans `REVIEW/` : le changement complet des étapes 1-6.
- `docs/PLAN.md` — plan à exécuter (étape 7 seule restante).
- `docs/ETAT.md` — mémoire projet + décisions figées.
- `docs/CARTE.md` — carte du code + section « Tâche en cours ».
- `neothesia/src/chords.rs` — NOUVEAU : `ChordSpan`, `deduce_chords`, `detect_in_window`, `smooth_names`, tests.
- `neothesia/src/song.rs` — `Song.chords` + `Song::new`.
- `neothesia/src/main.rs` — `mod chords;`.
- `neothesia/src/locals.rs` — `deduced_chords()`/`deduced_chords_subtitle()` (en/pl).
- `neothesia/src/scene/playing_scene/mod.rs` — `draw_deduced_chords` + appel sous `deduced_chords()`.
- `neothesia/src/scene/playing_scene/top_bar/mod.rs` — toggle « Deduced Chords » dans settings.
- `neothesia-core/src/config/model.rs` — `AppearanceConfigV1.deduced_chords` (default true).
- `neothesia-core/src/config/mod.rs` — getter/setter `deduced_chords()`.
- `midi-file/src/file.rs` — `MidiFile { measures, tracks, musical_track_ids() }` (fenêtres = `measures`).
- `midi-file/src/track.rs` — `MidiNote`, `MidiTrack { has_drums, has_other_than_drums }`.

## Non copiés
- `neothesia/src/scene/freeplay/mod.rs` — contient `chords::deduce_name` (gabarits riches) : à comparer, mais hors du diff.
- `midi-file/Adele_Skyfall.mid` — binaire de test (130 Ko), non copié ; à ouvrir dans l'app.
- `Release/neothesia.exe` — binaire final livré (12.8 Mo).
