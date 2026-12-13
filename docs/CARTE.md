# CARTE — Cascade

## Tâche en cours
- **Release v0.6.0** — DÉCLENCHÉE : version bump `cascade` 0.5.0→0.6.0 (commit `156ed5b`), tag `v0.6.0` poussé → workflow `release.yml` (Publish) build ubuntu/windows/macos + CLIs et upload sur le GitHub Release. Suivi : onglet Actions du repo. flatpak manifest → pointe vers le miroir flathub (inchangé, à mettre à jour après).
- **Renommage Neothesia → Cascade (niveau C) + clean + suppression métronome** — TERMINÉ (commit + push `main`).
  - ✅ **Métronome SUPPRIMÉ** (décision user « A ») : consts `METRO_*`, champs `metronome_*`, `metronome_icon` + `include_bytes! Metro.png`, fns `next_beat_after`/`update_metronome`/`cycle_metronome`/`metronome_level` (`playing_scene/mod.rs`), bouton + `metro_w`/recadrage `total` (`top_bar/mod.rs`), `MidiPlayer::set_program` (mort après), `git rm assets/Metro.png`. `cargo check -p cascade` 0 warning. GARDÉS `tempo_track`/`time_signature` (midi-file, tests).
  - ✅ Build release → copié `Release/cascade.exe`. Commit « Supprime le métronome » + `git push origin main` OK.
- **Renommage + clean** — TERMINÉ (2 commits).
  - ✅ `git mv` : crates `cascade*`, `Lancer Cascade.bat`, `.github/app/Cascade.app`, `flatpak/com.github.bruntalowsky.cascade.*`.
  - ✅ sed global sur fichiers textuels suivis : `Neothesia→Cascade`, `neothesia→cascade`, `PolyMeilex→Bruntalowsky`, `polymeilex→bruntalowsky` (workspace Cargo.toml + crates, cascade/src/**, cascade-core/**, nuon, midi-file, makefile, flake.nix, flatpak/*, .github actions+workflows, Info.plist, Lancer Cascade.bat, README, typos.toml, docs/). Cargo.lock régénéré (noms `cascade*`).
  - ✅ `cargo check -p cascade` = **0 warning** ; tests : cascade 34 ok, midi-file 7 ok (⚠️ `../test.mid` = FIXTURE test, PAS supprimable — restauré après erreur). cascade-ai compile. cascade-cli échoue SANS FFmpeg installé = env. préexistant, pas lié au renommage.
  - ✅ Clean : supprimés `REVIEW/`, `REVIEW.zip`, `HANDOFF_CLAUDE.md`, `crash_log.txt`, `test_log.txt`, `sin_wave.sf2`, `scratch_run.log` (GARDÉS `test.mid`, `default.sf2`).
  - ✅ Code mort : `time_to_percentage` supprimé ; `locals::menu::tracks()/delete()` supprimés ; `Sections::at/visible` → `#[cfg(test)]` (utilisés par tests) ; `resources.rs home()/xdg_config()` → `#[cfg(unix)]` (branch Linux) ; `main.rs mut` retiré ; `sections_io Err(e)→Err(_)`.
  - ✅ Save atomique (tmp+rename) : `cascade-core/src/config/mod.rs save()` + `sections_io save_sections`.
  - ✅ Métronome supprimé (voir plus haut) ; cascade-ai GARDÉ (défaut).
  - ⚠️ CASSURE : sidecars `*.cascade.json` (anciens `*.neothesia.json` non migrés), `cascade.log`, settings.ron à côté de l'exe (inchangé mais dir xdg `~/.config/cascade` Linux).
  - Commit 1 fait : « Renommage Neothesia -> Cascade (...) » (main).
- **GitHub** — TERMINÉ : remote `origin` = https://github.com/Bruntalowsky/Cascade (public), push `main` OK (merge `--allow-unrelated-histories` du README initial distant, README local gardé). Email commit = jeanjean.poubelus@gmail.com. Credential manager déjà OK.
- **Accords déduits par mesure — étapes 1-6 TERMINÉES** (`cargo test` 34 passed, `cargo check` OK), EN ATTENTE validation utilisateur (étape 7 STOP).
  - `cascade/src/chords.rs` (NOUVEAU) : `ChordSpan{start,end,name}` (start/end = `Duration`), `deduce_chords(file)` = `detect_in_window` par fenêtre `file.measures.windows(2)` + `smooth_names` (fill gap) + merge spans adjacents identiques ; score 2×membres + 3 si basse = tonique ; triades M/m ; canal 9 + pistes drums-only exclus ; triades via `BTreeSet<u8>`. Nommage "C"/"Am" (différent de `freeplay::chords::deduce_name` qui donne "CM" — 2 modules nommés `chords`, pas de collision, ne pas confondre).
  - `song.rs` : `Song.chords: Vec<crate::chords::ChordSpan>` calculé dans `Song::new`.
  - `cascade-core/src/config` : `AppearanceConfigV1.deduced_chords` (default **true**, `#[serde(default = ...)]`) + getter/setter `deduced_chords()`/`set_deduced_chords()`.
  - `playing_scene/mod.rs` : `draw_deduced_chords(ctx)` (après `draw_sections`) — label `nuon::label` x=10 w=110 à `y_top` de chaque span visible (`y_bottom > 0 && y_top < keyboard_top`), `current` = `now >= start && now < end` en **f32** (`as_secs_f32()`, `time_without_lead_in()` retourne f32 !) ; accord courant en grand font 34 centré `keyboard_top - 78` ; appelé sous `ctx.config.deduced_chords()` AVANT `super::render_nuon`.
  - `top_bar/mod.rs` settings : toggle `settings_row_toggler` « Deduced Chords » après Chord Identifier.
  - `locals.rs` mod playing : `deduced_chords()`/`deduced_chords_subtitle()` (en/pl).
  - À faire : build --release + copie `Release/` puis STOP (validation user : 2 morceaux).
- **Bug : logo Suppr invisible dans Track Editor (plusieurs cartes)** — DIAGNOSTIC + FIX, EN ATTENTE validation utilisateur.
  - Cause : `NuonRenderer.image_map` tenait UNE image GPU par texture ; `Image::clone()` partage les buffers wgpu → le dernier `set_rect` écrasait tous les clones (tous les X dessinés au dernier rect, hors scissor du scroll).
  - Fix : `NuonImage { master, pool: Vec<Image>, used }` dans `scene/mod.rs` : une image indépendante par usage/frame ; `pool.used` reset chaque frame ; `Image::clone_independent` (`pipeline.rs`) = `Image::new` sur les mêmes bytes (buffers propres).
- **Logo Play/Suppr + popup confirmation suppression** — TERMINÉ, commit `c47bb86`, EN ATTENTE validation utilisateur.
  - `menu_scene/mod.rs` : champs `logo_play/logo_suppr: ImageIdentifier` (chargement `include_bytes!` `../../../../assets/Logo_Play.png` / `Logo_Suppr.png` via `nuon_renderer.add_image`). Gros bouton Play accueil = `neo_btn().size(140,140)` + `nuon::image(logo_play).size(140,140)` par-dessus (icônes blanches sur fond coloré ; `nuon::Button` n'a PAS de champ image).
  - `tracks.rs` : `track_card(..., logo_suppr: ImageIdentifier)` (fonction free → paramètre, import `cascade_core::render::ImageIdentifier`) ; bouton ✕ sans `.label`, `nuon::image(logo_suppr).x(6).y(6).size(28,28)` centré (bouton 40 px).
  - Bouton Play accueil (commit `16fce6a`) : pleine largeur w=450, h=140, SANS tooltip ; logo 140×140 centré `.x((w-140)/2)` par-dessus.
  - Popup : `Popup::ConfirmDelete { track_id }` (enum `popup: Popup` copiable, `close()`). `tracks_page_ui` : `TrackCardEvent::Delete` → local `confirm_delete: Option<usize>` (PAS `self.popup` dans la closure = conflit de borrow avec `song`) → `self.popup = ConfirmDelete` APRÈS la closure. Rendu dans `main_ui` APRÈS le match pages : `nuon::layer().overlay(true)` + quad 340×190 + 2 labels + Confirm (`song.remove_track(tid)`) / Cancel. Strings `locals::menu::confirm()/cancel()/confirm_delete_title()/confirm_delete_body()`.
- **Track Editor + Supprimer piste** — TERMINÉ (étapes 1-6 `[x]`, commit `92a2ee7`), EN ATTENTE validation utilisateur (étape 7 STOP).
  - `delete_track` (midi-file) + test roundtrip ; `Song::remove_track` (delete + `Song::new`) ; `tracks.rs` : `TrackCardEvent::Delete`, bouton ✕ rond rouge si >2 pistes, break après suppression (ids shiftent).
  - `locals.rs` : `track_editor()`/`delete()` ajoutés, `practice()` supprimé. Ordre accueil : Select File → Play → Track Editor → Settings → Exit.
  - Pièges : `track_id` ≠ index ; `nuon::Button` n'a PAS `.tooltip()` ; `neo_btn` = `.icon()/.label()/.size(w,h)`.
- **Zone de trigger : décalage uniquement en mode mains** — étapes 1-2 `[x]`, EN TEST utilisateur (étape 3 STOP).
  - `is_edit_mode()` (playing_scene/mod.rs l.~46) = QUE `is_hands_separator_active()`. Supprimés : `loop_active()`, `!sections.is_empty()` (régression : sections persistées via sidecar JSON → toujours vrai en jeu), `section_pending_start`.
  - `current_trigger_offset()` inchangé : 0 en jeu, `TRIGGER_OFFSET`=100 px en mode mains. `cargo check` + `build --release` OK, `Release/cascade.exe` = 12772352 o.
  - `loop_active()` / `section_pending_start` restent définis dans top_bar (pas de warning, `pub`).
- **Overlay modes lecture (1 bouton/track, 2 états)** — TERMINÉ + VALIDÉ (5/5). Bouton gauche inactif : cause = nuon dérive l'ID du bouton sur son label → 2 boutons même état = même ID, le premier avale le `PressEnd` du second. Fix = `.id(Id::hash("track_mode_{idx}"))` (track_modes_overlay.rs l.54). FIX MAPPING : remappé sur `file.musical_track_ids()`, écriture par `track_id`. Puis INVERSION des x (1ʳᵉ→droite, dernière→gauche) car les voix étaient inversées (cyan pilotait la piste bleue au lieu de la violette). `cargo check`+`build --release` OK, exe `Release/` 12773376 o. EN TEST utilisateur.
  - `playing_scene/track_modes_overlay.rs` (NOUVEAU) : `pub fn overlay(this, ctx)` dessine 2 boutons sur `this.nuon` — track 0 à gauche (x=12), track N-1 à droite (x=win_w−12−W), W=170/H=54, y=centre vertical. Tap = toggle `PlayerConfig::Auto`↔`Human` écrit dans `config.tracks[idx].player`.
  - **Piège nuon** : `Color` n'implémente QUE `From<[u8;3]>`, `From<[f32;4]>`, `From<[u8;4]>` — PAS `[f32;3]` (nuon/src/lib.rs l.37-53). Couleurs = `[u8;3]` (Auto=[46,184,74] vert, PlayAlong=[0,172,190] cyan, hover=[90,90,90]).
  - `mod.rs` : `mod track_modes_overlay;` + `track_modes_overlay::overlay(self, ctx);` appelé APRÈS `TopBar::update(self, ctx)`, AVANT `super::render_nuon(...)` (l.~1054).
  - `PlayerConfig` (song.rs l.10) : `Mute/Auto/Human`, `Copy+PartialEq` ; `Auto`=lecture continue, `Human`=Play Along (attend la touche).
- **Zone tactile split + double-tap tablette** — étapes 1-2 `[x]`, `cargo check` + `cargo build --release` OK, exe copié dans `Release/`.
  - `SPLIT_HIT_HALF_WIDTH = 20.0` px (const, mod.rs l.~20) — élargit la bande de saisie de `split_line_at` sans toucher au dessin.
  - `hands_mode_nav_moved: bool` → `hands_mode_nav_start_y: Option<f32>` ; `moved = |y_relâche − y_appui| > 10.0` (tolérance doigt) ; fenêtre double-tap 350→500 ms.
  - TERMINÉ + testé tablette.
- **Top bar tablette (boutons tactiles)** — terminé, commit `4541745`.
  - `top_bar/mod.rs` : `pub const TOP_BAR_HEIGHT: f32 = 150.0` ; `panel()` bg 150 px, rangée boutons `translate y(25)` (h=50), ProggressBar `y(TOP_BAR_HEIGHT-50)` (bande 100-145) ; helper `button()` = 56×50, radius 8.
  - `panel_left` : back arrow `.pos(12,0)` ; **Fractionner ici / Annuler déplacés à GAUCHE** (x=86) quand hands actif (retirés de panel_right).
  - `panel_center` : recalc centré — BPM (w=110, `text_justify End`) → pill tempo (seg 56 + « % » 110 + seg 56, h=44) → métronome (44×44) ; gaps 15.
  - `panel_right` : de la droite → Play (72×50, **vert** [46,184,74]) x=-92 ; Settings (56×50, **orange** [249,115,22]) x=-160 ; Loop (90×50, jaune/orange actif) x=-262 ; Hands (56×50, **teal** [20,130,160], actif [93,188,255]) x=-330 ; ✕ (60×50, rouge) x=-402 ; Section (110×50, vert) x=-524.
  - `settings_panel` y = TOP_BAR_HEIGHT ; animation `-TOP_BAR_HEIGHT + 5.0`.
  - `playing_scene/mod.rs` : `use self::top_bar::{TopBar, TOP_BAR_HEIGHT}` ; les 2 `cursor.y > 75.0` → `> TOP_BAR_HEIGHT` (l.~1128 outside_top_bar, l.~1252 above_keys nav).
  - **Bannière template NON collée** (JPG non supporté par cascade-image, PNG seul).
- **Crash tablette au démarrage — résolu par forçage backend GPU** — diagnostic : log tablette s'arrête APRÈS `adapter: Intel UHD 620 (Vulkan)` et AVANT `device créé` → crash dur du pilote Vulkan sur `request_device`. Solution : `main.rs` lit `gpu_backend.txt` à côté de l'exe → `std::env::set_var("WGPU_BACKEND", ...)` (format wgpu : `vulkan,metal,dx12,gl`). Vérifié : wgpu-30 RESPECTE `WGPU_BACKEND` (log : `Trying to initialize GPU with: Backends(DX12)`). Test local OK (RTX 4090, Dx12). Commit `6d48359`. `Release/` : `cascade.exe` mis à jour + `gpu_backend.txt` = `dx12`. À faire si ça échoue sur tablette : essayer `gl`, puis `vulkan,gl`.
- **Release debug tablette (bis)** — log tablette v1 : crash DUR pendant init GPU (aucun PANIC), après « Trying to initialize GPU » → cause : adapter/device wgpu. Ajouté : logs d'étape dans `wgpu-jumpstart/src/gpu.rs` (`instance créé`, `surface créée`, `adapter: AdapterInfo`, `device créé`) + filtre `wgpu_hal=info` dans `main.rs`. Test local OK (RTX 4090 Vulkan). `Release/cascade.exe` mis à jour.
- **Release debug tablette** — `main.rs` : `TeeLog` (impl `std::io::Write`) teed stderr → `cascade.log` à côté de l'exe via `env_logger::Target::Pipe` ; panic hook écrit `PANIC: {info}` dans le log ; `RUST_BACKTRACE=1` ; log de startup (version, exe, GPU). Testé local OK. `Release/cascade.exe` mis à jour.
  - Piège : `log::Write` n'existe plus (log 0.4.34) — env_logger 0.11.11 utilise `std::io::Write` (`Target::Pipe(Box<dyn Write + Send + 'static>)`) ; `Builder::target(...)`, pas `write_target`.
- **Zone de trigger selon mode** — plan `docs/PLAN.md` étapes 1-6 `[x]` — **VALIDÉ par l'utilisateur**.
  - `mod.rs` : `trigger_line_pos(pos, offset)` ; `PlayingScene::is_edit_mode()` (hands active **ou** loop active **ou** sections **ou** pending) → `current_trigger_offset()` = TRIGGER_OFFSET sinon 0 ; `trigger_line()` ; `apply_trigger_layout(ctx)` (shader `set_trigger_offset` + guidelines `set_pos` + labels) appelé chaque frame dans `Scene::update()` et dans `resize()`.
  - `time_to_y(win_h, speed, time, t, offset)` — tous les callers (note rect, split zones, sections, split_line_at) passent `current_trigger_offset()`.
  - Trait rouge de trigger (2ᵉ barre) dessiné **uniquement** en mode édition (if `is_hands_separator_active`).
  - Bascule de mode gérée par le call par frame — pas de hook dans top_bar nécessaire.
- **Métronome / clicker — PLAN ABANDONNÉ** (ne fonctionne pas). Code en place :
  - `midi-file` : `TempoTrack::events()` pub + `bpm_at(Duration)` ; `MidiFile.time_signature: (u8,u8)` (1ʳᵉ TimeSignature, défaut 4/4) + tests.
  - `playing_scene/mod.rs` : champs `metronome_level/next_tick/beat/sounding` + `metronome_icon: ImageIdentifier` (créé dans `new()` via `add_image`, **local `nuon_renderer`** — le champ est déjà créé avant le struct-literal) ; `update_metronome()` (canal 9, key 80 forte/76 faible, NoteOff 100 ms, legato, re-sync anti-rafale, `bpm_at` × vitesse), `cycle_metronome()`, `metronome_level()`.
  - `top_bar/mod.rs` `panel_right` : bouton x=-100 (entre gear -160 et play -40) = `click_area("MetronomeButton")` + `nuon::image(metronome_icon)` 20×20 + quad gris semi-transparent `[0.15;3,0.7]` si level 0 (nuon n'a PAS d'API opacité — quad superposé).
  - **nuon** : `nuon::image`/`button` SANS méthode opacité ; `quad` accepte alpha `[r,g,b,a] f32` (blending PREMULTIPLIED) ; `click_area(id: impl Into<Id>)` prend un id (string OK).
  - **Piège** : `cascade-image` ne supporte PAS les PNG grayscale/LA (`load.rs:41` panique « GrayscaleAlpha png not supported ») — icônes en RGBA obligatoires (Metro.png converti).
- ~~Interface tablette : Practice + Play central~~ — terminée + validée (18/11).
  - `locals.rs` mod menu : `practice()` (en "Practice" / pl "Ćwiczenia"). `tracks()` désormais inutilisé (warning, gardé).
  - `menu_scene/mod.rs` `main_page_ui` : colonne centrale (x=win_w/2, y=win_h/5) = logo → Select File (w=450,h=80) → **Practice** (ouvre `Page::TrackSelection`) → **gros Play** (w=450,h=110, icone `icons::play_icon()`, `state::play`, seulement si song chargé) → **Settings** → **Exit** (w=450,h=80, mêmes largeurs, sous le Play). Bas : freeplay à gauche, label song, Play icone à droite. Bouton « pistes » supprimé.
  - `tracks.rs` `tracks_page_ui` : petit Play bas-droite remplacé par le **même gros Play** (w=450,h=110, icone, `y(-50)`, centré). Back arrow conservée.
  - Commits : `2b041a8`, `99a1777`, `909ac4c`, `67dfdc8` (Settings/Exit colonne centrale).

## Terminé (sessions 16-18/11)
- **Séparateur de mains** : `song.rs` `HandSplit`/`effective_hand(s)` ; `playing_scene` zones+drag (LMB placer, RMB supprimer) ; `top_bar` Fractionner (S)/Annuler.
- **Son navigation (scrub)** : drag vertical → blips canal 0 vel 50, `set_time_quiet` (pas `clear()`), `expire_scrub_blips`.
- **Sections/loops** : `song.rs` `Section(s)` (`add` dé-duplique, `most_visible`) ; `playing_scene` `draw_sections` (fill 0.019/border 0.188), loop dans `update_midi_player` (±lead_in, pré-roulement 250 ms, gap 2 s `loop_gap`) ; `top_bar` Section (mode marqueurs), Loop (jaune/actif orange), ✕ (`most_visible`).
- **Ligne de trigger** : `TRIGGER_OFFSET=100.0` px (`trigger_line_pos()`) ; `waterfall/pipeline` `TimeUniform.trigger_offset` + `set_trigger_offset`, shader arrête notes là ; trames mesures (GuidelineRenderer) + labels ancrés dessus ; trait rouge 4 px poussé dans `update()`. Son reste synchro temps musical.
- **Snap bornes** : `top_bar` `snap_to_measure` (pure, `partition_point`) sur `file.measures`.
- **Persister sections** : sidecar JSON `<stem>.cascade.json` (ms), `sections_io.rs` (`sections_path`/`load_sections`/`save_sections`), derive serde `Section`, `SectionFile` `#[serde(default)]` ; chargement `load_song_sections(&player)` AVANT le struct-literal ; `TopBar::save_sections_file(this)` (assoc fn) après add/remove. `serde`+`serde_json` dans `cascade/Cargo.toml`.
- **Autre** : fullscreen au démarrage ; Exit menu = `CascadeEvent::Exit` direct (pas popup) ; pill central « N% » état d'origine + label « N BPM » (base×vitesse) à gauche (`x = centre - pill_w/2 - 90`, `text_justify(End)`).

## Décisions en vigueur
- Couleurs mains (Synthesia) : G (93,188,255), D (199,106,249), Both (51,255,102). `Hand::color()`.
- Piste musicale = ≥1 note ; 1ʳᵉ = Right, 2ᵉ = Left, autres = Both. `effective_hand(s)` = override > split > piste. Save mains : D→track0, G→track1, backup `.bak` + `.tmp`+rename.
- Sections en temps MUSICAL ; `player.time()`/`set_time()` ABSOLUS (lead-in 3 s) → toujours ±lead_in.
- Loop = section dont le début est le + proche de la tête ; bouton Loop orange actif.
- `/review` uniquement si demandé. Ne jamais modifier les tests. Test : `midi-file/Adele_Skyfall.mid`.

## Fichiers clés
- `cascade/src/song.rs` — `Section(s)`, `HandSplit`, `effective_hand(s)`, serde, tests.
- `cascade/src/sections_io.rs` — sidecar JSON load/save.
- `cascade/src/scene/menu_scene/mod.rs` — `main_page_ui` (layout ci-dessus).
- `cascade/src/scene/menu_scene/tracks.rs` — `tracks_page_ui` (gros Play central).
- `cascade/src/scene/menu_scene/neo_btn.rs` — `.icon()`=centre sans texte, `.label()`, `.tooltip()`, `.size(w,h)`.
- `cascade/src/scene/playing_scene/mod.rs` — `draw_sections`, `update_midi_player`, `vertical_scrub`, `scrub_sound`, `trigger_line_pos`, `load_song_sections`.
- `cascade/src/scene/playing_scene/top_bar/mod.rs` — `panel_right`, `add_section`, `toggle_loop`, `remove_section`, `snap_to_measure`.
- `cascade/src/scene/playing_scene/midi_player.rs` — `set_time` (clear), `set_time_quiet`, `play_note`/`stop_note`.
- `cascade-core/.../waterfall/mod.rs` — `NoteList::get/iter` (pas indexable), `trigger_offset`.
- `Lancer Cascade.bat` = `start /D %~dp0 target\release\cascade.exe`.

## Faits vérifiés
- nuon : `translate().add_to_current` cumulatif ; `translate().build(ui,|ui|…)` scope isolé qui restaure → préférer `.build`.
- `quad_renderer_fg.clear()` en début d'`update()` → re-pousser quads chaque frame.
- Jump : `player.set_time` + `keyboard.reset_notes()` (visuel seul).
- `Duration` pas d'`.abs()` → `as_secs_f64()`.
- Warnings préexistants non bloquants : `home`, `xdg_config`, `time_to_percentage`, `Sections::at/visible`, `tracks()`.

## Outils
- `cargo check -p cascade` uniquement (--workspace casse sur ffmpeg-sys-next). TOUJOURS `cargo build --release` avant test user.
- `taskkill //F //IM cascade.exe` avant build ; `rm -f nul` avant `git add` (le `2>nul` crée un fichier `nul`).
- Lancer : `cmd //c "Lancer Cascade.bat"` depuis Git Bash, CWD = repo root (default.sf2).
- LF (.gitattributes) ; .bat en CRLF. `edit_file_tool` : match exact 1 fois.
