# CARTE — Neothesia

## Tâche en cours
- **PLAN « Sections / Loops multiples » (docs/PLAN.md, approuvé user « yes »)** : sections multiples coexistantes. Bouton vert « Section » (start=playhead, end=+5s) crée ; rendu = cadre outline orange/vert alterné opacity 50% pleine hauteur waterfall ; bouton jaune « Loop » = boucle la section VISIBLE (remplace looper unique) ; bouton rouge « ✕ » = supprime la section visible (règle majorité >50% écran). STOP test user après chaque bouton.
  - **Étape 1 ✅ (commit `5629ef5`)** : `song.rs` — `Section { start, end }` (Copy,Eq) + struct `Sections` (indépendante de `SongConfig` pour ne PAS casser le littéral de test `test_config()`) : `as_slice()`, `add` (supprime les sections CHEVAUCHANTES, garde non-chevauchantes, push, re-tri), `remove_at`, `at(t)`, `visible(view_start,view_end)` (plus grand overlap ET >50% de la vue). 3 tests OK (19/19 suite). ⚠ `add` : la 1ʳᵉ version (retain `s.end<=start` + trim) cassait le test → corrigée en `retain(|s| s.end<=start || s.start>=end)` (non-overlap). Sections/Section = `crate::song::Section(s)`.
  - **Prochaine : Étape 2** — rendu des cadres dans `playing_scene/mod.rs` (quad outlines orange/vert alternés, opacity 50%, pleine hauteur waterfall). S'inspirer de `draw_hand_split_zones`. `Sections` à stocker dans `PlayingScene` (pas SongConfig).
- **PLAN « Quitter sans confirmation » (docs/PLAN.md) — ét.1-4 ✅ (commit `346cb73`), ét.5-6 ✅ VALIDÉ user — PLAN TERMINÉ** : bouton « Exit » menu principal → `NeothesiaEvent::Exit` direct. Supprimés : `Page::Exit` (state.rs), `go_back` cas pile vide (ne descend plus sous Main), `exit_page_ui` + branchement window_event (mod.rs), `locals::menu::exit_question/no/yes`. `cargo check` OK.
- **FIX coupure scrub (17/11) ✅ VALIDÉ user** : la « coupure quand on bouge la navigation » = `vertical_scrub` appelait `set_time` (= `clear()` = `output.stop_all()`) à CHAQUE move souris → coupait les blips `scrub_sound`. Fix : nouveau `MidiPlayer::set_time_quiet(time)` (`midi_player.rs`) = `playback.set_time` + drain `update(ZERO)` + `send_midi_programs_for_timestamp` SANS `clear()` ; `vertical_scrub` l'appelle à la place de `set_time`. Les blips tiennent alors leur durée (legato/`expire_scrub_blips` gèrent les NoteOff). Commit `8176f8d`. **PLAN scrub TERMINÉ (ét.1-6 ✅).**
- **PLAN « Son pendant la navigation (scrub) » (17/11, docs/PLAN.md) — TERMINÉ ét.1-6 ✅** : drag vertical (play ET mains) fait sonner les notes croisées ; relâcher = silence. Mécanisme : `scrub_active: Vec<(idx, Duration)>` (champ PlayingScene), `scrub_sound` (play_note canal/pitch/vel de la note + `load_programs` pour le timbre), `expire_scrub_blips(delta)` appelé dans `update()` (pas de timer dans la couche son), blip 150 ms, hook dans `vertical_scrub` (fonction unique play+mains). Commits : `af45d1c`(ét.1 preview, remplacé), `57ec43b`(ét.1 play/stop/load_programs), `732ccf7`(ét.2-4), +build. **PLAN A+B (mélodie continue + blip au flip) ANNULE — malentendu.**
  - `midi_player.rs` : `play_note(ch,key,vel)`/`stop_note(ch,key)` (canal de la note) + `load_programs(t)` (= `send_midi_programs_for_timestamp`). `keyboard.reset_notes()` = visuel seul, ne coupe PAS le synth → blip survit.
  - Note : `notes()` = `NoteList`, PAS indexable (`notes[idx]` = E0608) → `.get(idx)` ; `std::mem::take(&mut self.scrub_active)` (E0507 sinon).
  - **Scrub = son du clavier** (fix user 17/11) : le trigger clavier (scene/mod.rs ~L190) = **canal 0, vel 100**, touche dans la portée. `scrub_sound`/`stop_note` donc canal 0 + vel 100 + filtre `keyboard.range().contains(note)` ; `load_programs` seulement si ≥1 note croisée (sinon « bips étranges » sans notes).
  - **SYNCHRO CLAVIER (fix user 17/11)** : `vertical_scrub` passait les bornes en temps ABSOLU (lead-in 3 s) alors que `note.start` et la tête visuelle sont en temps MUSICAL → les notes sonnaient 3 s avant l'intersection clavier. Fix : `from_song`/`to_song` via `time_without_lead_in().max(0.0)` ; `load_programs(hi + player.lead_in())` (conv. set_time = temps absolu ; getter `lead_in()` = `playback.leed_in().clone()`).
- **PLAN « Navigation drag en mode play » (17/11, docs/PLAN.md)** : ét.1-2 ✅ (champ `nav_last_y`, bloc zone neutre play au-dessus du clavier dans `window_event` — `y>75 && y<keyboard.pos().y`, réutilise `vertical_scrub`). Ét.3 STOP = test utilisateur (build release en cours).
- **PLAN « Overlay : validation double-clic + navigation drag vertical » (17/11, docs/PLAN.md)** — sens : drag BAS = avancer. Fermeture uniquement par bouton. Ét.1-4 ✅. Corrections user : `vertical_scrub` référentiel ABSOLU (`player.time()`), `replace_song` préserve temps+pause.
- **CRASH FIX (13ccfff)** : `add_split_here` (top_bar) paniquait `from_secs_f32` négatif quand lecture dans les 3 s de lead-in (`time_without_lead_in()` < 0) → clamp `.max(0.0)`. ✅ confirmé user.
- **PLAN TERMINÉ ✅** : drag nav OK, double-clic assignation OK, **MIDI vérifié dans MidiEditor** (notes bien réparties sur Track 0/1). Plan overlay clos.
- Astuce debug : lancer avec `RUST_BACKTRACE=1 target/release/neothesia.exe > crash_log.txt 2>&1 &` (le .bat perd la sortie console).
- Objectif précédent : corrections P1-P3 (plan « Corrections 17/11 »). P1 son (fix path sf2), P2 overlay ✅ confirmé OK, P3 barre de coupure (diagnostic log → fix).
- Objectif : corrections P1-P3 (plan dans docs/PLAN.md, section « Corrections 17/11 »). P1 son (fix path sf2), P2 overlay ✅ confirmé OK, P3 barre de coupure (diagnostic log → fix).
- Historique : séparateur dynamique — étapes 1-8 ✅ (étape 8 confirmée par utilisateur : overlay + boutons OK).
- Étape 1 ✅ (commit 22d85c0) : song.rs — `HandSplit { start, pitch }`, `SongConfig.hand_splits` (trié, sans doublon), `active_split` (partition_point), `split_hand` (pitch < coupure = Left), `effective_hand` (override > split > piste = UNIQUE source), `effective_hands`, `add_split` (hérite coupure active sinon `hand_separator`, no-op si doublon), `set_split_pitch`, `remove_split_at`. Tests 16/16 OK.
- Étape 2 ✅ : waterfall `set_hand_mapping(config, layout, hands: Option<&[Hand]>)` ; `NoteList::as_slice()`. `apply_hands_separator` = `effective_hands(waterfall.notes().as_slice())`.
- Étape 3 ✅ + 3b ✅ : flip (clic G) + `save_hands` utilisent `effective_hand(idx, note)` ; guard save = overrides vides **et** splits vides ; index de note accessible via `NoteKey` (keyboard.rs).
- Étape 4 ✅ : `time_to_y` partagé ; zones + lignes de split (quad_renderer_bg, `draw_hand_split_zones`) ; `split_line_at` (hit-test 6 px), `pitch_at_cursor` (rposition keys par x).
- Étape 5 ✅ (commit 7c5c229) : bouton « Fractionner ici » (`TopBar::add_split_here`, temps = `time_without_lead_in + animation_offset`) + touche S.
- Étape 6 ✅ (commit c128e6c) : drag de la ligne de split (`hands_mode_drag_split: Option<usize>`), LMB press = start drag, cursor_moved = `set_split_pitch`, RMB release = `remove_split_at` ; flip/jump gardés par `on_split_line.is_none()`. Dans `window_event` le receiver est `self` (pas `this` — E0425 sinon).
- Étape 7 ✅ : `TopBar.hands_snapshot: Option<(HashMap<usize, Hand>, Vec<HandSplit>)>` pris à l'entrée du mode ; bouton « Annuler » (70×30, x(-80) dans le frame scoped `build`) → `cancel_hands_separator` restaure le snapshot, sort SANS `save_hands`, re-applique, reprend lecture si `hands_was_playing`. Échap = « Continuer » (sauvegarde) — annulation = bouton explicite uniquement (hypothèse).
- ⚠ FIX layout (2 fixes) : (1) `nuon::translate().add_to_current` est CUMULATIF et persiste — le code de l'étape 5 déplaçait toggle+icônes de -110 en mode mains → corrigé par frame scopée `build(ui, |ui| …)`. (2) avec l'offset `-110`, les boutons (110 px / 70 px) **chevauchaient les icônes de transport** (30×30, zone [win_w−120, win_w]) → offset `-320` (relatif à win_w−30 déjà posé) : « Fractionner ici » [win_w−350, win_w−240], « Annuler » [win_w−430, win_w−360], icônes transport [win_w−120, win_w] → sans collision. Fond gris `[67,67,67]` + log `[hands] top_bar: draw buttons` (à retirer si OK utilisateur).
- Étape 8 ✅ (17/11) : boutons visibles + cliquables confirmés (capture utilisateur).
- P1 (son) ✅ P1 FINI (ét. 3 confirmé utilisateur) : `resources.rs` Windows `default_sf2()` = 1ʳᵉ EXISTANTE parmi [exe-dir/default.sf2, ./default.sf2, CARGO_MANIFEST_DIR/../default.sf2] (avant : `./default.sf2` seul). Log `[synth] chargement soundfont: <path>` ajouté dans `synth_backend.rs run()` (couvre fluid+oxi). Release rebuild OK. **Lanceur** : `Lancer Neothesia.bat` = `start /D %~dp0 target\release\neothesia.exe` (CWD=repo root, où default.sf2 existe). settings.ron a `soundfont_path: None` → fallback default_sf2() utilisé. Ét. 3 (son OK) = vérif utilisateur.
- ⚠ BUG edit_file_tool : a mangé un `)` dans `#[cfg(all(feature=…))]` de synth_backend.rs lors d'un edit → syntax error. Vérifier les délimiteurs après edit dans ce fichier.
- P3 (barre) : bloc mode mains `window_event` (L600-680) : LMB press → `hands_mode_drag_split=Some(i)`, cursor_moved → set_split_pitch, RMB released → remove_split_at, LMB released → reset. `split_line_at` = hit-test 6 px + bande y (formule time_to_y L327). `WinitEvent` : pressed/released = événements distincts (pas de confusion G/D possible).
- P3 ✅ CAUSE TROUVÉE + FIX (commit 743f6b0) : log du drag = pitchs 0–11 corrompus → `piano_layout::Key::note_id` est OCTAVE-RELATIF (0–11, voir piano-layout/src/lib.rs `Octave::new`, const C=0..B=11) ; `layout.keys` est en ordre de pitch CROISSANT à partir de `range.start()` (octaves concaténées, x offset cumulatif) → `pitch_at_cursor` = `layout.range.start() + idx` (idx = `rposition(|k| x >= k.x())`). `KeyboardRange` (range.rs) : `start()/end()/contains()/count()`. Pitch garanti dans la plage → ligne toujours visible/hit-testable. **Ét. 7 confirmée utilisateur (17/11) — P3 FINI.**
- ⚠ `set_split_pitch` (song.rs L155) ne valide PAS la plage — tout appelant doit envoyer un pitch valide (le seul : drag, maintenant corrigé).
- Fichiers : song.rs · waterfall/mod.rs · playing_scene/mod.rs · playing_scene/top_bar/mod.rs · keyboard.rs · neothesia-core/src/utils/resources.rs.

### DIAGNOSTIC (17/11, parseur byte-level indépendant)
- `Geralt of Rivia.mid` actuel (5807 o, = .bak) : format=1, 2 pistes, trk0 840 on/off équilibrés, trk1 6 on/off équilibrés, TOUS les événements parsent, pas d'overrun ni trailing. → **structurellement VALIDE** selon mon parseur strict (running-status géré).
- `mididump.exe` = scénario codé en dur, IGNORE l'arg fichier → inutilisable pour dump. Ne pas s'y fier.
- Hypothèse : soit le fichier testé par l'user est un ancien/caché, soit un check strict de Midi Editor échappe à mon parseur (piste VIDE intermédiaire ? ordre on/off ?). À trancher par re-prod du save réel sur une copie PRISTINE + validation stricte.
- `target` (app, L297-317) : right→musical[0], left→musical[1] (sinon max+1), Both→max+1 (≥2) ou max+2 (1 musicale). RISK : `unassigned=max+2` en cas 1 musicale peut laisser la piste `max+1` VIDE (n_tracks=max_dest+1 la crée vide) → piste vide intermédiaire = suspect pour Midi Editor.
- a) hover : quad poussé chaque frame, log `[hands] hover: {idx}` seulement au changement.
- b) save.rs : `X.mid.bak` si absent (1ʳᵉ sauvegarde), écriture `X.mid.tmp` puis `fs::rename` (remplace la cible sous Windows ; `rename_replace` n'existe pas en std stable).
- c) `musical_track_ids()` exclut les pistes batterie-seule (`has_drums && !has_other_than_drums`) ; `SongConfig::new(&MidiFile)` unique source de vérité.
- d) `save_hands(ctx)` : après OK, `MidiFile::new(src)` → `Song::new` (overrides vides) → `NeothesiaEvent::Play` (main.rs L148 reconstruit scène/clavier/waterfall). Appelé via `close_hands_separator(this, ctx)` (bouton + Échap).

## Règles mains (en vigueur, 17/11)
- Piste musicale = piste avec ≥1 note, ordre du fichier : `MidiFile::musical_track_ids()` (file.rs).
- 1ʳᵉ musicale = Right, 2ᵉ = Left, autres = Both (non assigné → couleur par piste). `SongConfig::new` (song.rs).
- Couleurs (config/model.rs) : Left bleu (93,188,255), Right violet (199,106,249), Both vert (51,255,102). `Hand::color() -> &'static ColorSchemaV1`.
- Overrides : `SongConfig.hand_overrides: HashMap<usize, Hand>`, clé = index NoteList (trié par start). Clic G = flip, clic D = jump.
- Save (sortie du mode édition, bouton ou Échap) : Right → musical[0] (sinon 0), Left → musical[1] (sinon max+1), Both → max+1 (≥2 pistes) ou max+2.

## Fichiers clés
- neothesia/src/song.rs — `HandSplit`, `SongConfig { hand_splits }` + API splits + `effective_hand/effective_hands` (source unique §2 spec) ; `Section { start, end }` + `Sections` (add/remove_at/at/visible) pour les loops multiples (ét.1) ; tests (441 lignes).
- midi-file/src/save.rs — `MidiFile::save_hands(path, target)` : relit la source, apparie on/off, déplace vers la piste cible, `Smf::write_std`.
- midi-file/src/file.rs — `MidiFile { path, format, tracks… }`, `musical_track_ids()`.
- neothesia/src/song.rs — `SongConfig`, `TrackConfig.hand`.
- playing_scene/mod.rs — `apply_hands_separator`, `save_hands`, `hands_mode_note_rect`, `update_hands_mode_hover`, bloc mode mains dans `window_event`.
- playing_scene/top_bar/mod.rs — toggle mode mains, `add_split_here`, `cancel_hands_separator` (snapshot, sans save), `close_hands_separator` (save + sortie) ; `hands_snapshot`.
- neothesia-core/src/render/waterfall/mod.rs — `set_hand_mapping`, `build()` (filtre `channel != 9`), `NoteList::get/iter` (`inner` est pub(crate)).

## Faits vérifiés
- nuon : `translate().add_to_current` est CUMULATIF et persiste au-delà du bloc ; `translate().build(ui, |ui|…)` scope le frame (revert après). Bouton posé à `translation_stack.translate(pos)` ; `.label()` (pas `.text()`) ; `HandSplit` = `crate::song::HandSplit`, `Hand` = `neothesia_core::config::Hand`.
- `TopBar::button()` = 30×30 (pas 50×50 du default nuon) ; icônes droite dans [win_w−120, win_w] : note_list, gear, loop, play (ordre → gauche). Boutons du centre (zoom) en [win_w/2−45, win_w/2+45] → zone [win_w−400, win_w−120] libre pour les boutons mains.
- `quad_renderer_fg.clear()` en début d'`update()` : pousser les quads à CHAQUE frame.
- Math écran : keyboard_y = H − H/5 ; h = max(duration, 0.1)·|speed| ; speed = animation_speed / scale_factor ; time = player.time_without_lead_in() + animation_offset.
- Jump : `player.set_time(start)` + `keyboard.reset_notes()`.
- midly 0.5.3 : `Smf::parse` emprunte le buffer (garder `data` vivant) ; delta = newtype (`.as_int()`) ; `TrackEventKind` a 5 variantes dont `Escape` ; Format SingleTrack + >1 piste = invalide → passer en `Parallel` avant `write_std`.
- Fichiers de référence : Skyfall et Pokemon = 2 pistes bien configurées (ch.0) ; Geralt = 1 piste ; FF7 = mélodie sur track 1, track 0 vide.

## Outils
- `cargo check -p neothesia` uniquement (--workspace échoue : ffmpeg-sys-next hors-ligne).
- cargo et git disponibles dans le PATH. Commit après chaque étape validée par cargo check.
- Fins de ligne LF (.gitattributes) ; .bat/.ps1 en CRLF.