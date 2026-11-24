# 📋 État du projet — Neothesia (SIOE : séparateur de mains + sections/loops)
_Date : 18/11/2026 · Branche : main · Dernière tâche = interface tablette (Practice + Play central), code fini, validation user à faire_

## ✅ Fait

**Interface tablette (18/11) — code TERMINÉ, étape 5 (validation user) EN ATTENTE**
- `locals.rs` : `practice()` (en "Practice" / pl "Ćwiczenia").
- `menu_scene/mod.rs` `main_page_ui` : colonne centrale = Select File → **Practice** (ouvre `Page::TrackSelection`) → **gros Play** (w=450, h=110, icone `play_icon`, seulement si song chargé) → **Settings** → **Exit** (même largeur, alignés, sous le Play — user a demandé l'alignement au lieu du bas d'écran). Bas : freeplay gauche, label song, Play icone droite. Bouton « pistes » supprimé.
- `tracks.rs` : petit Play bas-droite remplacé par le même gros Play central (h=110, `y(-50)`, centré) ; back arrow conservée.
- Commits : `2b041a8`, `99a1777`, `909ac4c`, `67dfdc8`. `cargo check -p neothesia` + `cargo build --release` OK.

**Persister les sections (18/11) — TERMINÉ, validé (user a enchaîné sur le plan tablette)**
- Sidecar JSON `<chanson>.neothesia.json` à côté du .mid (pas de méta dans le MIDI) ; `Duration` en ms ; erreurs → log.
- `song.rs` (serde), `sections_io.rs` (nouveau), `playing_scene/mod.rs` (`load_song_sections` AVANT le struct-literal), `top_bar/mod.rs` (`TopBar::save_sections_file(this)`). `serde`+`serde_json` dans `neothesia/Cargo.toml`. Tests OK. Commit `74130a8`.

**Base (sessions précédentes) — TERMINÉ + validé**
- Audio : cpal + oxisynth, SF2 `default.sf2`. Séparateur de mains (splits, zones, drag, auto-save mains dans le MIDI).
- Son pendant la navigation : blips vel 50, `set_time_quiet`, `expire_scrub_blips`.
- Sections/loops multiples : `Section(s)`, `draw_sections` (fill 0.019/border 0.188), loop (pré-roulement 250 ms, gap 2 s `loop_gap`), boutons Section/Loop (orange actif)/✕.
- Ligne de trigger `TRIGGER_OFFSET=100 px` (visuel ; son synchro temps musical) + trames mesures + labels ancrés dessus ; snap bornes sur `file.measures` (`snap_to_measure`).
- Fullscreen au démarrage ; Exit menu = direct (pas de popup) ; pill « N% » + label « N BPM » (base×vitesse) à gauche.

## 🧭 Décisions figées

1. Couleurs mains (Synthesia) : G (93,188,255), D (199,106,249), Both (51,255,102).
2. Ne jamais modifier les tests. Fichier test : `midi-file/Adele_Skyfall.mid`.
3. Piste musicale ≥1 note ; 1ʳᵉ=Right, 2ᵉ=Left, autres=Both. `effective_hand(s)` = override > split > piste.
4. Exit menu = `NeothesiaEvent::Exit` direct, sans confirmation.
5. `/review` UNIQUEMENT si demandé explicitement.
6. Sections en temps MUSICAL ; `player.time()`/`set_time()` ABSOLUS (lead-in 3 s) → toujours ±lead_in.
7. Loop = section dont le début est le + proche de la tête ; bouton orange quand actif. ✕ = `most_visible`.
8. Ligne de trigger = visuel seulement (`TRIGGER_OFFSET=100 px`) ; le son reste sur le temps musical.
9. Bornes de section snapées sur la mesure MIDI la + proche.
10. Sections persistées en sidecar JSON (ms) à côté du .mid.
11. Menu tablette : colonne centrale Select File / Practice / gros Play icône / Settings / Exit alignés ; bouton « pistes » supprimé ; Practice ouvre la page de pistes qui garde le même gros Play.

## ⏭️ Prochaine étape

1. **Validation user (étape 5, STOP)** : `Lancer Neothesia.bat` → menu = Select File / Practice / gros Play / Settings / Exit alignés en colonne ; Practice → page de pistes avec gros Play identique ; Play fonctionne des 2 pages.
2. Si OK : cocher étape 5 `docs/PLAN.md`, commit, MAJ CARTE.md (tâche → TERMINÉ).
3. (Optionnel) sauvegarder l'état du bouton Loop actif ; drag des bornes de section.

## ⚠️ Problèmes connus / questions ouvertes

- `cargo check --workspace` casse sur `ffmpeg-sys-next` (hors-ligne) → toujours `cargo check -p neothesia`.
- `TRIGGER_OFFSET=100 px` : valeur agent, à ajuster visuellement si besoin.
- Warnings préexistants non bloquants : `home`, `xdg_config`, `time_to_percentage`, `Sections::at/visible`, `locals::menu::tracks()`.

## 🔧 Environnement

Windows 10 (19045) · Git Bash · rustc/cargo 1.100.0 · hors-ligne · wgpu 30 + winit 0.30. Lanceur : `Lancer Neothesia.bat` (CWD = repo root pour `default.sf2`) → TOUJOURS `cargo build --release` avant test user. `taskkill //F //IM neothesia.exe` avant build ; `rm -f nul` avant `git add` (le `2>nul` crée un fichier `nul`). LF (.gitattributes) ; .bat en CRLF.

## Métronome (18/11)
- Canal 9 = crash silencieux (exit=0 au test, thread audio oxisynth) : NE PAS UTILISER. Canal 0 = porte le morceau (coupe les notes 76/80) : NE PAS UTILISER.
- Fix appliqué : canal 15 + ProgramChange 115 ; calage sur `file.measures` ; plus de × speed_multiplier dans l'intervalle. `cargo check -p neothesia` à lancer, puis test utilisateur (lecture 100 % puis 50 %).
