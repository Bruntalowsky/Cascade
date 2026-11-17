# 📋 État du projet — SIOE (séparateur de mains, portage dans Neothesia)
_Date : 17/11/2026 · Branche : main · Séparateur dynamique (splits) implémenté étapes 1-8 ; corrections P1/P2 validées ; P3 (barre) fixé, à tester utilisateur_

## ✅ Fait

**Base (sessions précédentes)**
- Audio interne : cpal + oxisynth, SF2 `default.sf2` ; MIDI out : midir. Barre du haut overlay validée.
- v1/v2 séparateur de mains + mode overlay + couleurs Synthesia + auto-save des mains dans le MIDI (track 0=D, 1=G) : validés.

**Séparateur dynamique (splits, 17/11) — étapes 1-8**
- `neothesia/src/song.rs` : `HandSplit { start, pitch }`, `SongConfig.hand_splits` (trié, sans doublon), `active_split` (partition_point), `split_hand` (pitch < coupure = Left), `effective_hand`/`effective_hands` (override > split > piste = source unique), `add_split` (hérite coupure active sinon `hand_separator`), `set_split_pitch`, `remove_split_at`. Tests OK.
- `neothesia-core/src/render/waterfall/mod.rs` : `set_hand_mapping(config, layout, hands: Option<&[Hand]>)`.
- `playing_scene/mod.rs` : `apply_hands_separator` = `effective_hands` ; flip (clic G) + `save_hands` utilisent `effective_hand` ; `time_to_y` partagé ; zones + lignes de split (`draw_hand_split_zones`) ; `split_line_at` (hit-test 6 px) ; drag (`hands_mode_drag_split`, LMB=start, cursor_moved=`set_split_pitch`, RMB=suppression) ; `TopBar.hands_snapshot` (Annuler restaure sans save, Échap=sauvegarde).
- `top_bar/mod.rs` : bouton « Fractionner ici » (touche S) + « Annuler ».
- Étape 8 : boutons visibles + cliquables (capture utilisateur).

**Corrections 17/11**
- P1 (son) ✅ confirmé : `neothesia-core/src/utils/resources.rs` Windows `default_sf2()` = 1ʳᵉ EXISTANTE parmi [exe-dir, CWD, repo-root] ; log `[synth]` chemin SF2.
- P2 (overlay) ✅ confirmé.
- P3 (barre) ✅ CAUSE TROUVÉE + FIX (commit 743f6b0) : `piano_layout::Key::note_id` est OCTAVE-RELATIF (0–11) → `pitch_at_cursor` stockait des pitchs hors plage → ligne ignorée par rendu/hit-test (« disparition »). Fix `playing_scene/mod.rs` `pitch_at_cursor` : `pitch = layout.range.start() + idx` (`layout.keys` en ordre de pitch croissant) → toujours dans [21,107]. `cargo check` + build release OK.

## 🧭 Décisions figées

1. Base = Neothesia (Rust). Couleurs mains (Synthesia) : Gauche = bleu (93,188,255), Droite = violet (199,106,249), Both/non-assigné = vert (51,255,102).
2. Ne jamais modifier les tests.
3. Assignation mains par track MIDI : 1ʳᵉ musicale = Right, 2ᵉ = Left, autres = Both (non assigné) — `MidiFile::musical_track_ids()`.
4. Encodage des mains dans le MIDI = track (droite→0, gauche→1, Both→inchangé) ; auto-save à la sortie du mode édition.
5. Séparateur dynamique : source unique = `effective_hand` (override > split > piste). Split hérite de la coupure active sinon `hand_separator` (60).
6. `set_split_pitch` (song.rs) ne valide PAS la plage — tout appelant doit envoyer un pitch valide (seul appelant = drag, corrigé).

## ⏭️ Prochaine étape

1. **Tester P3 (ét. 7)** : `Lancer Neothesia.bat` → Skyfall → mode mains → poser un split, le **glisser** → ligne reste visible + suit la souris + mains changent ; clic D = suppression ; flip hors ligne OK. Vérifier log `[hands] coupure t=… → pitch N` avec N dans [21,107].
2. (Optionnel, hors périmètre) élargir bande de hit `split_line_at` 6→12 px si drag encore sensible.
3. Améliorations loop (ticks, multi-régions, pré-roll, compteur) en attente de validation.

## ⚠️ Problèmes connus / questions ouvertes

- `cargo check --workspace` casse sur `ffmpeg-sys-next` (hors-ligne) → toujours `-p neothesia`.
- Warning préexistant `main.rs:261` (unused_mut), non bloquant.
- P3 à confirmer utilisateur (fix appliqué, pas encore testé).

## 🔧 Environnement

Windows 10 (10.0.19045) · Git Bash · rustc/cargo 1.100.0 · VS Build Tools 2022 · hors-ligne · wgpu 30 + winit 0.30 · édition 2024 · workspace 11 crates. Raccourci : `Lancer Neothesia.bat` (racine) → `target\release\neothesia.exe`.
