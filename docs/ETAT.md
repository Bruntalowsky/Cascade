# 📋 État du projet — Neothesia (SIOE : séparateur de mains + sections/loops)
_Date : 18/11/2026 · Branche : main · Dernière tâche = persister les sections (sidecar JSON), code fini, validation user à faire_

## ✅ Fait

**Base (sessions précédentes)**
- Audio interne : cpal + oxisynth, SF2 `default.sf2` ; MIDI out : midir. Barre du haut overlay validée.
- v1/v2 séparateur de mains + mode overlay + couleurs Synthesia + auto-save des mains dans le MIDI (track 0=D, 1=G) : validés.

**Séparateur dynamique (splits) — TERMINÉ ✅**
- `song.rs` : `HandSplit { start, pitch }`, `active_split`, `split_hand`, `effective_hand(s)` (override > split > piste), `add_split`/`set_split_pitch`/`remove_split_at`. Tests OK.
- `playing_scene/mod.rs` : `apply_hands_separator` = `effective_hands` ; flip + `save_hands` via `effective_hand` ; `time_to_y` partagé ; zones + lignes de split ; drag (LMB=placer, RMB=supprimer) ; Annuler restaure.
- `top_bar/mod.rs` : boutons « Fractionner ici » (S) + « Annuler ».

**Son pendant la navigation (scrub) — TERMINÉ ✅**
- Drag vertical (play ET mains) fait sonner les notes croisées (son clavier : canal 0, vel 100, timbre `load_programs`) ; relâcher = silence.
- `midi_player.rs` : `play_note`/`stop_note`, `set_time_quiet` (sans `clear()`) → blips non coupés pendant le drag ; `expire_scrub_blips(delta)` dans `update()`.

**Quitter sans confirmation — TERMINÉ ✅**
- Bouton « Exit » menu → `NeothesiaEvent::Exit` direct (aucun popup).

**Sections / Loops multiples — TERMINÉ ✅ VALIDÉ user**
- `song.rs` : `Section { start, end }` + `Sections` : `add` (supprime chevauchantes), `remove_at`, `visible` (seuil 50 %), `most_visible` (sans seuil). Tests OK.
- `playing_scene/mod.rs` : `draw_sections` (cadres orange/vert + borne en attente jaune) ; loop dans `update_midi_player` avec correction lead-in 3 s.
- `top_bar/mod.rs` : bouton vert « Section » (MODE MARQUEURS : 1er clic = borne, 2e = section 1, 3e = section 2…) ; bouton jaune « Loop » (actif = orange) ; bouton rouge « ✕ » supprime la section la plus visible.

**Affiner sections/loops : zone neutre + mesures + snap — code TERMINÉ ✅, étape 6 (validation user) PENDING**
- `waterfall/pipeline/mod.rs` + `shader.wgsl` : `TimeUniform.trigger_offset` + `set_trigger_offset` (commits `ffc4505`).
- `playing_scene/mod.rs` : `const TRIGGER_OFFSET=100.0` + `trigger_line_pos()` ; `time_to_y` ajusté ; **lignes de trigger + trames de mesure MIDI (GuidelineRenderer) ancrées sur la ligne de trigger** (`05150da`/`a88ab15`/`7c75d9a`). Le son reste calé sur le temps musical (l'offset n'affecte que le visuel).
- **Trait de la ligne de trigger visible** : quad identique au trait rouge du clavier (`[0.25,0.02,0.02]`, 4 px, largeur clavier) poussé dans `update()` (`16c588d`).
- **Sections plus discrètes** : fill 0.10→0.05, bordure 0.50→0.25, épaisseur 3→1.5 px (`16c588d`).
- **Snap bornes** : `top_bar/mod.rs` `snap_to_measure(measures:&[Duration],t)` (pure, testable, `partition_point` + dist `as_secs_f64` ; vide → inchangé) appelée dans `add_section` sur `player.song().file.measures`. Tests `snap_nearest_measure`, `snap_edges_and_empty` OK (`fced782`).
- **Loop pré-roulement 250 ms** : `update_midi_player` (wrap) + `toggle_loop` (activation hors section) repartent à `section.start - 250 ms` (pas `< 0`) → la note posée pile au début de section sonne au lieu d'être déclenchée pile au saut (`53656a7`).
- Dernier `cargo check -p neothesia` OK (0 erreur, warnings préexistants) ; `cargo test -p neothesia` snap OK ; `cargo build --release` OK.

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
10. ✕ supprime la section au plus grand overlap (`most_visible`, sans seuil 50 %).
11. Zone clavier = inchangée (20 % bas écran). Ligne de trigger = trait vert au-dessus du haut du clavier (`TRIGGER_OFFSET=100 px`) : notes + trames + étiquettes s'y arrêtent ; **le SON reste synchronisé sur le temps musical** (l'offset est purement visuel).
12. Bornes de section se SNAPENT sur la mesure MIDI la + proche (`snap_to_measure`), mesures calculées en 4/4 par midi-file (pas de TimeSignature).
13. Sections persistées dans **sidecar JSON** `<stem>.neothesia.json` à côté du .mid (user validé, pas de méta dans le .mid) ; durée en ms ; sauvegarde à chaque add/remove, chargement à l'ouverture de `PlayingScene`.

**Volume navigation (18/11) — TERMINÉ, à valider**
- `playing_scene/mod.rs` `scrub_sound` : blips de navigation velocity 100 → **50** (user a demandé −30 %, puis 50). Via la velocity, pas le gain global synth. Commits `5e68bdb`/`d884503`. `cargo check` + `cargo build --release` OK.

**Persister les sections (18/11) — code TERMINÉ, étape 5 (validation user) EN ATTENTE**
- Choix user : **sidecar JSON** `<chanson>.neothesia.json` à côté du .mid (pas de méta dans le MIDI) ; `Duration` sérialisée en **ms** ; erreurs load/save → log, jamais panique.
- `neothesia/Cargo.toml` : `serde` (derive) + `serde_json` (workspace, déjà vendu).
- `song.rs` : derive serde sur `Section`, helper `serde_duration_ms`, `SectionFile { sections }` `#[serde(default)]` ; tests `section_file_roundtrip` / `section_file_empty_and_defaults`.
- `sections_io.rs` (nouveau, `main.rs` `mod sections_io;`) : `sections_path` / `load_sections` / `save_sections` ; test `std::env::temp_dir()` (pas de `tempfile` hors-ligne).
- `playing_scene/mod.rs` : `Self::load_song_sections(&player)` **avant** le struct-literal (sinon E0382, `player` y est moved).
- `top_bar/mod.rs` : `TopBar::save_sections_file(this: &PlayingScene)` appelée après `add`/`remove_at` dans `add_section`/`remove_section`.
- `cargo check -p neothesia` OK · `cargo test -p neothesia section` 7 ok · `cargo build --release` OK. Commit `74130a8`.

**Autre (18/11)**
- Fullscreen au démarrage (`main.rs`, `b4b0c1a`) ; % centré + BPM −15 px + opacités sections 0.019/0.188 (`68d1117`) ; pill restauré avant `8dd9dac` (`2c7f44d`/`f9f710f`).

## ⏭️ Prochaine étape

1. **Validation user (étape 5 du plan `docs/PLAN.md`, STOP)** : `Lancer Neothesia.bat` → créer 2 sections, Quitter, rouvrir la même chanson → sections présentes (cadre + frise) ; activer la loop → elle reboucle bien sur la section. Le fichier `midi-file/<chanson>.neothesia.json` doit exister.
2. (Optionnel) sauvegarder l'état du bouton Loop actif ; drag des bornes de section.
3. (Optionnel) élargir bande de hit `split_line_at` 6→12 px.

## ⚠️ Problèmes connus / questions ouvertes

- `cargo check --workspace` casse sur `ffmpeg-sys-next` (hors-ligne) → toujours `cargo check -p neothesia`.
- `notes()` renvoie un `NoteList` non indexable → `.get(idx)`.
- `Duration` n'a pas de `.abs()` → convertir `as_secs_f64()` avant.
- Warning préexistant `main.rs` (unused_mut) + `midi_player.rs` (dead_code `time_to_percentage`), non bloquants.
- `TRIGGER_OFFSET=100 px` : valeur agent, à ajuster visuellement si besoin.

## 🔧 Environnement

Windows 10 (19045) · Git Bash · rustc/cargo 1.100.0 · VS Build Tools 2022 · hors-ligne · wgpu 30 + winit 0.30 · édition 2024. Lanceur : `Lancer Neothesia.bat` (CWD = repo root pour `default.sf2`) → TOUJOURS `cargo build --release` avant test user. `taskkill //F //IM neothesia.exe` avant build ; `rm -f nul` avant `git add` (le `2>nul` crée un fichier `nul`). LF (.gitattributes) ; .bat/.ps1 en CRLF.
<EOF>