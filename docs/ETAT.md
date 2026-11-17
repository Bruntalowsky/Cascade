# 📋 État du projet — SIOE (séparateur de mains, portage dans Neothesia)
_Date : 17/11/2026 · Branche : main · Tous plans terminés et validés (splits, P1-P3, scrub, exit)_

## ✅ Fait

**Base (sessions précédentes)**
- Audio interne : cpal + oxisynth, SF2 `default.sf2` ; MIDI out : midir. Barre du haut overlay validée.
- v1/v2 séparateur de mains + mode overlay + couleurs Synthesia + auto-save des mains dans le MIDI (track 0=D, 1=G) : validés.

**Séparateur dynamique (splits) — ét.1-8 ✅**
- `neothesia/src/song.rs` : `HandSplit { start, pitch }`, `active_split`, `split_hand`, `effective_hand(s)` (override > split > piste), `add_split`/`set_split_pitch`/`remove_split_at`. Tests OK.
- `playing_scene/mod.rs` : `apply_hands_separator` = `effective_hands` ; flip + `save_hands` via `effective_hand` ; `time_to_y` partagé ; zones + lignes de split ; drag (LMB=placer, RMB=supprimer) ; Annuler restaure.
- `top_bar/mod.rs` : boutons « Fractionner ici » (S) + « Annuler ».
- P3 fix (743f6b0) : `pitch_at_cursor` = `layout.range.start() + idx` (`Key::note_id` est octave-relatif).

**Son pendant la navigation (scrub) — TERMINÉ ✅ (commits 57ec43b, 732ccf7, 8176f8d)**
- Drag vertical (play ET mains) fait sonner les notes croisées (son clavier : vel 100, timbre `load_programs`) ; relâcher = silence.
- `midi_player.rs` : `play_note`/`stop_note` (canal de la note), `set_time_quiet` (sans `stop_all`) → blips non coupés pendant le drag ; `expire_scrub_blips(delta)` dans `update()` (synth synchrone, pas de timer).
- PLAN A+B (mélodie continue) : ANNULE — malentendu.

**Quitter sans confirmation — TERMINÉ ✅ (commits 346cb73, 4a7856e, 37bc843)**
- Bouton « Exit » menu → `NeothesiaEvent::Exit` direct (ferme l'app, aucun popup).
- Supprimés : `Page::Exit`, `exit_page_ui`, branchement window_event, `locals::menu::exit_question/no/yes` ; `go_back()` ne descend plus sous Main (guard `len() > 1`).

## 🧭 Décisions figées

1. Couleurs mains (Synthesia) : Gauche = bleu (93,188,255), Droite = violet (199,106,249), Both = vert (51,255,102).
2. Ne jamais modifier les tests. Fichiers test : `midi-file/Adele_Skyfall.mid` (2 pistes), Pokemon, Geralt (1 piste), FF7.
3. Assignation mains par track MIDI : 1ʳᵉ musicale = Right, 2ᵉ = Left, autres = Both — `MidiFile::musical_track_ids()`.
4. Encodage mains dans MIDI = track (D→0, G→1, Both→inchangé) ; auto-save à la sortie du mode édition.
5. Source unique des mains = `effective_hand` (override > split > piste).
6. `set_split_pitch` ne valide pas la plage — l'appelant doit envoyer un pitch valide.
7. « Exit » ferme directement, sans confirmation ; autres boutons/raccourcis inchangés.
8. `/review` UNIQUEMENT si demandé explicitement.

## ⏭️ Prochaine étape

1. Rien en cours — demander l'objectif suivant à l'utilisateur.
2. (Optionnel, hors périmètre) élargir bande de hit `split_line_at` 6→12 px.
3. Améliorations loop (ticks, multi-régions, pré-roll, compteur) en attente de validation.

## ⚠️ Problèmes connus / questions ouvertes

- `cargo check --workspace` casse sur `ffmpeg-sys-next` (hors-ligne) → toujours `cargo check -p neothesia`.
- `notes()` renvoie un `NoteList` non indexable → `.get(idx)`.
- Warning préexistant `main.rs` (unused_mut), non bloquant.

## 🔧 Environnement

Windows 10 (19045) · Git Bash · rustc/cargo 1.100.0 · VS Build Tools 2022 · hors-ligne · wgpu 30 + winit 0.30 · édition 2024. Lanceur : `Lancer Neothesia.bat` (racine, CWD = repo root pour `default.sf2`). `taskkill //F //IM neothesia.exe` avant `cargo build --release`. LF (.gitattributes) ; .bat/.ps1 en CRLF.
