# CARTE — Neothesia

## Tâche en cours
- **Interface tablette : Practice + Play central** — plan `docs/PLAN.md` étapes 1-4 faites+committées (18/11), **étape 5 = STOP test user**.
  - `locals.rs` mod menu : `practice()` (en "Practice" / pl "Ćwiczenia"). `tracks()` désormais inutilisé (warning, gardé).
  - `menu_scene/mod.rs` `main_page_ui` : colonne centrale = Select File → **Practice** (w=450, ouvre `Page::TrackSelection`) → **gros Play** (w=450, h=110, `state::play`, rendu seulement si song chargé) → Settings → Exit.
  - `main_page_ui` bas-droite : bouton « pistes » (note_list_icon) **supprimé** ; freeplay + Play bas-droite conservés.
  - `tracks.rs` : Play bas-droite déjà présent (`state::play`) — aucune modif.
  - `cargo check -p neothesia` OK (warnings préexistant + `tracks()` unused).
- **Persister les sections (sidecar JSON)** — plan `docs/PLAN.md`, étapes 1-4 faites+committées (18/11), **étape 5 = STOP test user en attente**. Choix user : JSON `<stem>.neothesia.json` à côté du .mid (pas de méta dans le .mid).
  - `song.rs` : derive serde sur `Section`, helper `serde_duration_ms` (ms), `SectionFile { sections: Vec<Section> }` `#[serde(default)]` ; tests `section_file_roundtrip`/`section_file_empty_and_defaults`.
  - `sections_io.rs` (nouveau, `main.rs` `mod sections_io;`) : `sections_path`/`load_sections`/`save_sections`, erreurs → log. Tests `std::env::temp_dir()` (pas de `tempfile`).
  - `playing_scene/mod.rs` : `Self::load_song_sections(&player)` **avant** le struct-literal (E0382 sinon) ; struct champ `sections`.
  - `top_bar/mod.rs` : `save_sections_file(this: &PlayingScene)` (assoc fn dans `impl TopBar` → appeler `TopBar::save_sections_file(this)`, PAS `this.save_sections_file()` !) après `add`/`remove_at`.
  - `neothesia/Cargo.toml` : `serde`(derive)+`serde_json` (workspace). Commit : `74130a8`.
- **Volume navigation** (18/11, TERMINÉ) : blips de scrub velocity 100 → **50** dans `scrub_sound` (`playing_scene/mod.rs`). Commits `5e68bdb`/`d884503`. Via la velocity, pas le gain global synth. Build release OK.
- Plan « Loops : délai + tempo + rappel frise + opacité » (docs/PLAN.md) — **étapes 1-6 TERMINÉES + validées user (18/11)** (`de2b10f`, `8dd9dac`, `1756149`, `f7b16c3`, `40f6f5b`). `loop_gap: Duration` (PlayingScene) : dans `update_midi_player`, si > 0 → `saturating_sub(delta)` + retour sans avancer le player ; posé à 2 s au wrap ; remis à ZERO dans `toggle_loop` (désactivation) et `remove_section` non concerné. BPM : `TempoTrack::initial_bpm()`. Frise : bandes sections alpha 0.35 dans `proggress_bar_bg` (mapping absolu avec `leed_in`). Sections zone principale : fill 0.025 / border 0.125. **BPM (MAJ user 18/11)** : pill central = « N% » (état d'origine) ; label « N BPM » (base × vitesse, `as f32`) à GAUCHE du pill, même niveau (y=5, `x = centre - pill_w/2 - 90`, `text_justify(End)`, pill **restauré à l'état d'avant `8dd9dac`** (label 90px, boutons x=0/45, pill_w=90, centré) ; label « N BPM » à gauche du pill (-15 px), dans `panel_center`. Sections : fill **0.019** / border **0.188**. (Les ajouts « décalé 15 px » et « ajusté au texte » ont été revertés : `f30699d`, `a4676e0`.)
- Plan « Affiner sections/loops : zone neutre + mesures + snap » — TERMINÉ + validé user (17/11).
  - **Ligne de trigger** (verte, au-dessus du clavier) = `TRIGGER_OFFSET=100.0` px (`playing_scene/mod.rs` const + `trigger_line_pos()`). `waterfall/pipeline/mod.rs` : `TimeUniform.trigger_offset` + `set_trigger_offset` ; `shader.wgsl` L47 `keyboard_y - time_uniform.trigger_offset` → notes s'arrêtent là. `note_labels` + `GuidelineRenderer` ancrés sur `trigger_line_pos`. Le SON reste synchronisé sur le temps musical (l'offset n'affecte que le visuel).
  - **Loop pré-roulement** : `update_midi_player` (wrap) et `toggle_loop` (activation hors section) repartent à `section.start - 250 ms` (pas `< 0`) → la note posée pile au début de section sonne au lieu d'être déclenchée pile au saut.
  - **Ligne de trigger visible** : `update()` pousse un quad identique au trait rouge du clavier (`[0.25,0.02,0.02,1.0]`, 4 px, largeur clavier) à `trigger.y - 2.0`. **Sections** : fill 0.10→0.05, border 0.50→0.25, largeur 3→1.5 px.
  - **Snap bornes** : `top_bar/mod.rs` `snap_to_measure(measures:&[Duration],t) -> Duration` (pure, testable, `partition_point` + dist en `as_secs_f64` ; vide → inchangé) appelée dans `add_section` sur `player.song().file.measures`. Tests `snap_nearest_measure`, `snap_edges_and_empty`. Commits : `ffc4505`/`05150da`/`a88ab15`/`7c75d9a`/`fced782`.

## Sections / Loops (17/11, TERMINÉ, commits `5629ef5`→`12c0c0a`)
- `song.rs` : `Section { start, end }` (Copy,Eq) + struct `Sections` : `as_slice`, `add` (supprime chevauchantes), `remove_at`, `at`, `visible` (seuil 50 %), **`most_visible`** (sans seuil, pour ✕). `Section` est `Copy` → `*section` avant `remove_at` (E0502 sinon).
- `playing_scene/mod.rs` : `draw_sections` (cadres orange/vert alternés alpha 0.5, pleine hauteur waterfall, + borne en attente jaune) ; `update_midi_player` gère la loop (`player.time() >= sec.end + lead_in` → `set_time(sec.start + lead_in)` + `reset_notes`).
- `top_bar/mod.rs` : `add_section` (MODE MARQUEURS, `section_pending_start`), `toggle_loop` (choisit la section dont le **début** est le + proche de `view_start`, `as_secs_f32().abs()`), `remove_section` (via `most_visible`).
- **⚠ Lead-in 3 s** (`MidiPlayer::new`) : sections stockées en temps MUSICAL ; `player.time()`/`set_time()` = ABSOLUS → toujours `± lead_in` à la conversion. C'était le bug « loop au début ».
- Math écran : `speed = animation_speed/scale_factor` (`scale_factor` f64) ; `time = time_without_lead_in() + animation_offset` ; `keyboard_top = win_h - win_h/5.0` ; `view_end = time + keyboard_top/speed`.
- **Layout panel_right** (offsets depuis win_w, tous en scope `.build` depuis cur=-30, 10 px d'écart) : note_list -30..0 · play -70..-40 · Loop(70×30, jaune `[255,193,7]` / actif ORANGE `[255,128,0]`) -150..-80 · gear -190..-160 · Section(90×30 vert) -300..-210 · ✕(50×30 rouge) -360..-310 · (mode mains) Fractionner -500..-390, Annuler -580..-510.
- Hors périmètre : drag des bornes, sauvegarde dans le MIDI.

## Décisions en vigueur
- Piste musicale = piste avec ≥1 note, ordre du fichier ; 1ʳᵉ = Right, 2ᵉ = Left, autres = Both. `SongConfig::new` = source unique des mains. `effective_hand(s)` (song.rs) = override > split > piste.
- Save mains : Right → musical[0], Left → musical[1] (sinon max+1), Both → max+1 ou max+2. `save.rs` : backup `.bak` + écriture `.tmp` puis `fs::rename`.
- Couleurs mains : Left (93,188,255), Right (199,106,249), Both (51,255,102). `Hand::color()`.
- Son pendant la navigation (scrub) : drag vertical = blips 150 ms via `MidiPlayer::play_note` **canal 0, vel 100** (identique au clavier) + `load_programs` ; `set_time_quiet` (pas de `clear()`) pour ne pas couper les blips ; référentiel musical via `time_without_lead_in()`.
- Exit menu principal = `NeothesiaEvent::Exit` direct (pas de confirmation).

## Fichiers clés
- neothesia/src/song.rs — `SongConfig`, `HandSplit`, `Section(s)`, `effective_hand(s)` + tests.
- neothesia/src/scene/playing_scene/mod.rs — `draw_sections`, `update_midi_player` (loop+lead_in), `vertical_scrub`, `scrub_sound`, `save_hands`, bloc mode mains dans `window_event`.
- neothesia/src/scene/playing_scene/top_bar/mod.rs — `panel_right` (layout ci-dessus), `add_section`, `toggle_loop`, `remove_section`, `add_split_here`, `cancel/close_hands_separator`.
- neothesia/src/scene/playing_scene/midi_player.rs — `set_time` (clear), **`set_time_quiet`**, `play_note`/`stop_note`, `load_programs`, `time` (absolu), `lead_in()`.
- neothesia-core/src/render/waterfall/mod.rs — `set_hand_mapping`, `NoteList::get/iter` (PAS indexable).
- midi-file/src/save.rs, file.rs — `save_hands`, `musical_track_ids()`.
- neothesia-core/src/utils/resources.rs — `default_sf2()` (1ʳᵉ existante : exe-dir, ./, CARGO_MANIFEST_DIR/..).
- `Lancer Neothesia.bat` = `start /D %~dp0 target\release\neothesia.exe`. Test : `midi-file/Adele_Skyfall.mid`.

## Faits vérifiés
- nuon : `translate().add_to_current` CUMULATIF/persiste ; `translate().build(ui, |ui|…)` scope isolé qui RESTAURE → préférer `.build` par bouton. `TopBar::button()` = 30×30. `.label()`.
- `piano_layout::Key::note_id` = octave-relatif (0–11) ; `layout.keys` triés pitch croissant → `pitch_at_cursor = range.start() + idx`.
- `quad_renderer_fg.clear()` en début de `update()` → pousser les quads à chaque frame.
- Jump : `player.set_time(start)` + `keyboard.reset_notes()` (visuel seul, ne coupe pas le synth).
- midly 0.5.3 : `Smf::parse` emprunte le buffer ; `TrackEventKind` 5 variantes ; Format SingleTrack + >1 piste invalide → `Parallel` avant `write_std`.
- `Duration` n'a PAS de `.abs()` (E0599) → convertir `as_secs_f32()` avant.

## Outils
- `cargo check -p neothesia` uniquement (--workspace échoue : ffmpeg-sys-next hors-ligne). **TOUJOURS `cargo build --release` avant test user** (le .bat lance `target/release/neothesia.exe`).
- `taskkill //F //IM neothesia.exe` (double slash) avant `cargo build --release` ; `rm -f nul` avant `git add` (le `2>nul` crée un fichier `nul` qui casse `git add -A`).
- Debug crash : `RUST_BACKTRACE=1 target/release/neothesia.exe > crash_log.txt 2>&1 &`.
- Ne PAS toucher les tests. `edit_file_tool` : search text = match EXACT 1 fois.
- Fins de ligne LF (.gitattributes) ; .bat/.ps1 en CRLF.
