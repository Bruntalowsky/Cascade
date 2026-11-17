# 📋 État du projet — Neothesia (SIOE : séparateur de mains + sections/loops)
_Date : 17/11/2026 · Branche : main · Tous plans terminés et validés (splits, P1-P3, scrub, exit, sections/loops)_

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
- Drag vertical (play ET mains) fait sonner les notes croisées (son clavier : canal 0, vel 100, timbre `load_programs`) ; relâcher = silence.
- `midi_player.rs` : `play_note`/`stop_note`, `set_time_quiet` (sans `clear()`) → blips non coupés pendant le drag ; `expire_scrub_blips(delta)` dans `update()`.
- PLAN A+B (mélodie continue) : ANNULE — malentendu.

**Quitter sans confirmation — TERMINÉ ✅ (commits 346cb73, 4a7856e, 37bc843)**
- Bouton « Exit » menu → `NeothesiaEvent::Exit` direct (aucun popup). Supprimés : `Page::Exit`, `exit_page_ui`, textes.

**Sections / Loops multiples — TERMINÉ ✅ VALIDÉ user (commits 5629ef5→b4a7f9d→c066d6a→c300d49→cbd5d2c→772714c→c108d38→12c0c0a)**
- `song.rs` : `Section { start, end }` + `Sections` : `add` (supprime chevauchantes), `remove_at`, `at`, `visible` (seuil 50 %), `most_visible` (sans seuil). 3 tests OK.
- `playing_scene/mod.rs` : `draw_sections` (cadres orange/vert alternés opacity 50 % + borne en attente jaune) ; loop dans `update_midi_player` avec **correction lead-in 3 s**.
- `top_bar/mod.rs` : bouton vert « Section » (MODE MARQUEURS : 1er clic = borne, 2e = section 1, 3e = section 2…) ; bouton jaune « Loop » (actif = orange) boucle la section dont le **début** est le + proche du clavier ; bouton rouge « ✕ » supprime la section la plus visible (`most_visible`).
- Fixes user : chevauchement boutons (layout scoped `.build`, 10 px d'écart), loop décalée 3 s (référentiels musical vs absolu), ✕ inopérant avec 2+ sections (seuil 50 %).
- Hors périmètre : drag des bornes, sauvegarde des sections dans le MIDI.

## 🧭 Décisions figées

1. Couleurs mains (Synthesia) : Gauche = bleu (93,188,255), Droite = violet (199,106,249), Both = vert (51,255,102).
2. Ne jamais modifier les tests. Fichiers test : `midi-file/Adele_Skyfall.mid` (2 pistes), Pokemon, Geralt (1 piste), FF7.
3. Assignation mains par track MIDI : 1ʳᵉ musicale = Right, 2ᵉ = Left, autres = Both — `MidiFile::musical_track_ids()`.
4. Encodage mains dans MIDI = track (D→0, G→1, Both→inchangé) ; auto-save à la sortie du mode édition.
5. Source unique des mains = `effective_hand` (override > split > piste).
6. « Exit » ferme directement, sans confirmation.
7. `/review` UNIQUEMENT si demandé explicitement.
8. Sections stockées en temps MUSICAL ; `player.time()`/`set_time()` = ABSOLUS (lead-in 3 s inclus) → toujours `± lead_in` à la conversion.
9. Loop = section dont la borne de début est la + proche de la tête de lecture ; bouton Loop orange quand actif.
10. ✕ supprime la section au plus grand overlap (sans seuil 50 %) ; `visible` (seuil) reste pour d'autres usages.

## ⏭️ Prochaine étape

1. Rien en cours — demander l'objectif suivant à l'utilisateur.
2. (Optionnel, hors périmètre) drag des bornes de section, sauvegarde des sections dans le MIDI.
3. (Optionnel) élargir bande de hit `split_line_at` 6→12 px.

## ⚠️ Problèmes connus / questions ouvertes

- `cargo check --workspace` casse sur `ffmpeg-sys-next` (hors-ligne) → toujours `cargo check -p neothesia`.
- `notes()` renvoie un `NoteList` non indexable → `.get(idx)`.
- `Duration` n'a pas de `.abs()` → `as_secs_f32().abs()`.
- Warning préexistant `main.rs` (unused_mut), non bloquant.

## 🔧 Environnement

Windows 10 (19045) · Git Bash · rustc/cargo 1.100.0 · VS Build Tools 2022 · hors-ligne · wgpu 30 + winit 0.30 · édition 2024. Lanceur : `Lancer Neothesia.bat` (CWD = repo root pour `default.sf2`) → TOUJOURS `cargo build --release` avant test user. `taskkill //F //IM neothesia.exe` avant build ; `rm -f nul` avant `git add` (le `2>nul` crée un fichier `nul`). LF (.gitattributes) ; .bat/.ps1 en CRLF.
