# 📋 État du projet — Neothesia (SIOE : séparateur de mains + sections/loops + modes de lecture)

_Date : 03/12/2026 · Branche : main · Dernière tâche = overlay modes de lecture (2 boutons, 1 par piste), code fini, inversion voix faite, validation user en attente_

## ✅ Fait

**Overlay modes de lecture (03/12) — TERMINÉ, inversion voix faite, EN TEST user**
- `playing_scene/track_modes_overlay.rs` (NOUVEAU) : `pub fn overlay(this, ctx)` — 2 boutons sur `this.nuon` (W=170/H=54, y=centre vertical, marge 12). Tap = toggle `PlayerConfig::Auto`↔`Human` écrit dans `config.tracks` par `track_id`.
- Pilote les pistes **sonores** `file.musical_track_ids()` : 1ʳᵉ → bouton DROITE, dernière → bouton GAUCHE (inversé car les voix étaient inversées au test). 1 piste sonore → 1 bouton.
- Couleurs : Auto Play = vert [46,184,74], Play Along = cyan [0,172,190], hover [90,90,90].
- Piège nuon : `.id(Id::hash("track_mode_{track_id}"))` OBLIGATOIRE, sinon ID dérivé du label → 2 boutons même état partagent l'ID, le 1er avale le `PressEnd` du 2nd.
- Piège nuon : `Color` = `[u8;3]`/`[f32;4]`/`[u8;4]` seulement, PAS `[f32;3]`.
- `mod.rs` : `mod track_modes_overlay;` + appel APRÈS `TopBar::update`, AVANT `render_nuon`.
- Commits : `b36633a`, `3da23cb`, `85ca3df`. `cargo check -p neothesia` + `cargo build --release` OK. exe `Release/neothesia.exe` = 12773376 o.

**Interface tablette (18/11) — TERMINÉ + validé**
- `menu_scene/mod.rs` : colonne centrale Select File → Practice → gros Play (w=450,h=110, icone) → Settings → Exit alignés. `tracks.rs` : même gros Play. Bouton « pistes » supprimé.

**Persister les sections (18/11) — TERMINÉ + validé**
- Sidecar JSON `<chanson>.neothesia.json` à côté du .mid, `Duration` en ms. `sections_io.rs` (nouveau), `song.rs` (serde), `top_bar/mod.rs` (save). Tests OK.

**Base (sessions précédentes) — TERMINÉ + validé**
- Audio cpal + oxisynth, SF2 `default.sf2`. Séparateur de mains (splits, zones, drag, auto-save).
- Son pendant la navigation (blips vel 50, `set_time_quiet`, `expire_scrub_blips`).
- Sections/loops multiples : `draw_sections` (fill 0.019/border 0.188), loop (pré-roulement 250 ms, gap 2 s), boutons Section/Loop(orange actif)/✕.
- Ligne de trigger `TRIGGER_OFFSET=100 px` + trames mesures + snap bornes sur `file.measures`.
- Fullscreen au démarrage ; Exit menu = direct ; pill « N% » + « N BPM » (base×vitesse).

## 🧭 Décisions figées

1. Couleurs mains (Synthesia) : G (93,188,255), D (199,106,249), Both (51,255,102).
2. Ne jamais modifier les tests. Fichier test : `midi-file/Adele_Skyfall.mid`.
3. Piste musicale ≥1 note ; `effective_hand(s)` = override > split > piste.
4. Exit menu = `NeothesiaEvent::Exit` direct, sans confirmation.
5. `/review` UNIQUEMENT si demandé explicitement.
6. Sections en temps MUSICAL ; `player.time()`/`set_time()` ABSOLUS (lead-in 3 s) → ±lead_in.
7. Loop = section dont le début est le + proche de la tête ; bouton orange quand actif. ✕ = `most_visible`.
8. Ligne de trigger = visuel seulement ; le son reste sur le temps musical.
9. Bornes de section snapées sur la mesure MIDI la + proche.
10. Sections persistées en sidecar JSON (ms) à côté du .mid.
11. Menu tablette : Select File / Practice / gros Play / Settings / Exit alignés.
12. Overlay modes lecture : 2 boutons = pistes SONORES (`musical_track_ids()`), écriture par `track_id`, 1ʳᵉ→droite, dernière→gauche, Auto=lecture continue, Human/PlayAlong=attend la touche.

## ⏭️ Prochaine étape

1. **Validation user (STOP)** : `Release\neothesia.exe` → page de jeu, 2 boutons (gauche/violette, droite/bleue) ; chacun pilote SA voix indépendamment (Play Along = coupure, Auto Play = continue).
2. Si bug persiste : `log::info!` temporaire dans `midi_player.rs::update` (~l.70) loggueant `event.track_id` + `config.player` pour confirmer le dispatch.
3. (Optionnel) sauvegarder l'état du bouton Loop actif ; drag des bornes de section.

## ⚠️ Problèmes connus / questions ouvertes

- `cargo check --workspace` casse sur `ffmpeg-sys-next` (hors-ligne) → toujours `cargo check -p neothesia`.
- `TRIGGER_OFFSET=100 px` : valeur agent, à ajuster visuellement si besoin.
- Warnings préexistants non bloquants : `home`, `xdg_config`, `time_to_percentage`, `Sections::at/visible`, `locals::menu::tracks()`.

## 🔧 Environnement

Windows 10 (19045) · Git Bash · rustc/cargo 1.100.0 · hors-ligne · wgpu 30 + winit 0.30. Dev dans `C:\Users\mmetr\Desktop\LocalLLM\Neothesia` ; `Release\` = destination binaire. `taskkill //F //IM neothesia.exe` AVANT `cargo build --release` ; puis `cp target/release/neothesia.exe Release\`. LF (.gitattributes) ; .bat en CRLF.

## Métronome (abandonné)

Canal 9 = crash silencieux (thread audio oxisynth) ; canal 0 = porte le morceau. Fix appliqué = canal 15 + ProgramChange 115. **ABANDONNÉ** par user (ne fonctionne pas, on reviendra dessus).
