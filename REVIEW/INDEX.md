# INDEX — REVIEW

| Fichier | Rôle |
|---|---|
| PROBLEME.md | Résumé du problème (drag t=0 + double-clic sans effet visible), étapes tentées, hypothèses, questions. |
| PLAN.md | Plan « Overlay : validation double-clic + navigation drag vertical », ét.1-4 ✅, ét.5 STOP en cours. |
| ETAT.md | État du projet (tel quel). |
| CARTE.md | Mémoire de code : fichiers clés, API, pièges (tel quel). |
| diff.patch | `git diff HEAD~2 -- neothesia midi-file/src docs` : fixs option B + `replace_song` + log enrichi (commit 090a42f). |
| sortie.txt | Log du test utilisateur filtré (lignes `[hands]`, sans le spam `draw buttons`) : 253 lignes `nav`, 3 `assignation validée`. |
| neothesia/src/scene/playing_scene/mod.rs | `vertical_scrub` (le bug drag), `validate_hands` (option B), `commit_hands_to_file`, `save_hands`, `apply_hands_separator`, bloc zone neutre dans `window_event`. |
| neothesia/src/scene/playing_scene/top_bar.rs | Entrée/sortie mode mains, `hands_snapshot`, `close/cancel_hands_separator`, boutons. (copie de `top_bar/mod.rs`) |
| neothesia/src/scene/playing_scene/midi_player.rs | `set_time` (temps absolu), `time_without_lead_in`, `length`, `leed_in`, `replace_song` (nouveau, commit 090a42f). |
| neothesia/src/song.rs | `SongConfig`, `effective_hand(s)`, `hand_overrides`, `hand_splits`. |
| neothesia/src/main.rs | `NeothesiaEvent::Play` reconstruit toute la scène (alternative à l'option B). |
| midi-file/src/playback.rs | `PlaybackState` : `time()`, `set_time()`, `leed_in`, `length() = last_note_end + leed_in`. |
| midi-file/src/save.rs | `MidiFile::save_hands` : réécrit le MIDI avec les mains. |
| midi-file/src/file.rs | `MidiFile`, `musical_track_ids()`. |

## Non copiés
- `test_log.txt` (racine, 172 303 lignes) — filtré dans `sortie.txt`.
- `neothesia/src/scene/playing_scene/keyboard.rs` — hors périmètre des 2 bugs.
- `midi-file/src/midi_file/mod.rs` — API générique non incriminée.
