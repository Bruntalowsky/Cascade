# INDEX — REVIEW métronome crash silencieux

| Fichier | Rôle |
|---|---|
| PROBLEME.md | Énoncé, tentative, hypothèses, question à trancher |
| diff.patch | Diff complet du travail métronome (base `a56a741` → HEAD + non committé) : état exact sur disque |
| docs/PLAN.md | Plan métronome, étapes 1-5 faites, étape 6 STOP bloquée |
| docs/CARTE.md | Carte du code + pièges (PNG grayscale, nuon sans opacité) |
| docs/ETAT.md | État de session |
| neothesia/src/scene/playing_scene/mod.rs | Logique métronome : `update_metronome`, `cycle_metronome`, états, blips scrub (comparaison) |
| neothesia/src/scene/playing_scene/midi_player.rs | `play_note`/`stop_note`, `time_without_lead_in`, `is_paused` |
| neothesia/src/scene/playing_scene/top_bar/mod.rs | Bouton métronome (panel_center), cycle au clic |
| neothesia/src/output_manager/synth_backend.rs | Adaptateur oxi : `send_event(...).ok()`, `read_next()`, chargement soundfont |
| oxisynth/src/core/midi.rs | (dépendance, read-only) `noteon`/`inner_noteon`, `program_change`, gestion canal 9 |
| oxisynth/src/core/voice_pool/mod.rs | (dépendance) pool de voix : `release_voice_on_same_note`, `free_voice_by_kill`, `noteoff` |
| oxisynth/src/api/write.rs | (dépendance) `read_next()` du thread audio |

## Non copiés
- `oxisynth/src/api/midi.rs` (`send_event`), `oxisynth/src/core/mod.rs`, `oxisynth/src/core/settings.rs`, `oxisynth/src/lib.rs` — API fine et config `drums_channel_active` (défaut `true`, `lib.rs:75`)
