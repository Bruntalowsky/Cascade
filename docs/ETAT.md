# 📋 État du projet — SIOE
_Date : 17/11/2026 · git hors PATH (pas de commit) · Portage SIOE dans Neothesia (Rust) · v1 validée · v2 (mode overlay) TERMINÉ et testé OK par l'utilisateur · couleurs mains alignées sur Synthesia · assignation mains par track MIDI (track 0 = Droite, track 1 = Gauche) TERMINÉE · **auto-save des mains dans le fichier MIDI à la sortie du mode édition : implémenté, check + build OK, à tester**_

## ✅ Fait

**Base (sessions précédentes)**
- Audio interne : cpal + oxisynth, SF2 `default.sf2` ; MIDI out : midir. Barre du haut overlay validée.
- Système de loop analysé, non modifié.

**v1 — Séparateur de mains (VALIDÉ)**
- `Hand { Left, Right, Both }` + `TrackConfig.hand` + `SongConfig.hand_separator` ; `apply_hands_separator` dans `playing_scene/mod.rs` ; bouton icône dans `top_bar/mod.rs`.

**v2 — Mode overlay (VALIDÉ, testé OK ce jour)**
- `neothesia/src/song.rs` : `hand_overrides: HashMap<usize, Hand>` (index dans `NoteList::inner`) dans `SongConfig`.
- `neothesia-core/src/render/waterfall/mod.rs` : `set_hand_mapping`/`build` acceptent `Option<&HashMap<usize, Hand>>` ; accès publics `NoteList::get(idx)`/`iter()`.
- `neothesia/src/scene/playing_scene/mod.rs` : `hands_mode_hover`, `hands_mode_note_rect`, `update_hands_mode_hover` (surbrillance), bloc v2 dans `window_event` (clic G = flip main, clic D = jump, free-play bloqué, Échap = sortie + reprise).
- `top_bar/mod.rs` : popup v1 supprimé (747 → 510 lignes) ; toggle + `close_hands_separator` gardés.
- **Fix hit-test** : `h` était en secondes, pas pixels → `h = duration × |speed|` avec `speed = animation_speed / scale_factor` (cohérent shader + guidelines).
- **Logging console** : `log::info!` `[hands]` sur mode actif/désactivé, hover (change only), flip (idx, old→new), jump (idx, time).
- **Couleurs mains (alignées Synthesia)** : `Hand::color()` retourne `&ColorSchemaV1` (plus d'Option). Gauche = bleu (93,188,255), Droite = **violet (199,106,249)**, Non assigné/Both = **vert (51,255,102)** (`HAND_BOTH_COLOR` ajouté). Sites appelants mis à jour : `waterfall/mod.rs`, `playing_scene/keyboard.rs` (`config` → `_config`).

**Assignation mains par track MIDI (VALIDÉ spec utilisateur 16/11)**
- Règle définitive : **track 0 = main droite (violet)**, **track 1 = main gauche (bleu)**, toute autre track = non assignée (couleur par-piste, plus de vert forcé). Mappage déterministe par `track_id` (pas « la Nᵉ piste avec des notes »).
- `neothesia/src/song.rs` `SongConfig::new` : `match t.track_id { 0 => Hand::Right, 1 => Hand::Left, _ => Hand::Both }`.
- `neothesia-core/src/render/waterfall/mod.rs` `build()` : `Hand::Both` = non assigné → `color_schema[track_color_id % len]` (`.and_then(|h| (h != Hand::Both).then_some(h))`).
- **Contexte** : l'inversion initiale venait d'une piste 0 vide (tempo) + règle pair/impair. Fichiers d'exemple : voir « Exemples MIDI » ci-dessous.

**Exemples MIDI de référence (17/11, structures vérifiées avec midly)**
- `midi-file/Adele_Skyfall.mid` — 2 tracks (1025 + 954 notes, channel 0) = **bien configuré** (track 0 = D, track 1 = G).
- `midi-file/Pokemon_Theme_Song_piano.mid` — 2 tracks (1043 + 928 notes, channel 0) = **bien configuré**.
- `midi-file/Geralt of Rivia.mid` — **1 track** (846 notes, channel 0) = **rien d'assigné** (aucune main).
- **Règle associée (implémentée 17/11)** : `SongConfig::new` (`neothesia/src/song.rs`) — `multi_track = tracks.len() >= 2` ; `track 0 → Right` et `track 1 → Left` **uniquement si** le fichier a ≥ 2 tracks, sinon `Both` (non assigné, couleur par-piste). Vérifié check + build release OK.
- **Assumption (à confirmer)** : filtre canal laissé à `channel != 9` (exclu drums) ; pas passé à `== 0` pour ne pas jeter de notes légitimes.
- Vérifié : `cargo check -p neothesia` OK, `cargo build --release -p neothesia` OK. Raccourci : `Lancer Neothesia.bat` (racine) → `target\release\neothesia.exe`.

**Bug MIDI 1-track → 2-track (FIXÉ 17/11)**
- Cause : `save_hands` créait une 2ᵉ track (note déplacée vers track 1) sans mettre à jour `header.format` (restait `SingleTrack`/type-0) → fichier incohérent rejeté par midly et Midi Editor.
- Fix : `midi-file/src/save.rs` — si `n_tracks > 1`, `header.format = Format::Parallel` (type 1) avant `write_std`. Vérifié check + build release OK.

**Auto-save des mains dans le MIDI (implémenté 17/11, check + build OK)**
- Convention validée : la main est encodée **par track** — flip → droite = note déplacée vers track 0, gauche = track 1, Both/non-assigné = track d'origine. **Sauvegarde automatique à la sortie du mode édition** (bouton icône ou Échap), pas de bouton dédié.
- `midi-file/src/save.rs` (NOUVEAU, 142 lignes) : `MidiFile::save_hands(&self, path, target: impl FnMut(&MidiNote) -> Option<usize>)` — re-lit le fichier source (champ `path` mémorisé), apparie on↔off par `key` (NoteOn vel>0 ouvre, NoteOff/vel==0 ferme, comme `EventsBuilder`), déplace les 2 événements d'une note vers la track cible, conserve les autres events (tempo, meta, SysEx, Escape, program change) triés par (pulses, priorité, seq), réécrit via `Smf::write_std(File::create(path)?)`.
- `midi-file/src/file.rs` : champ `pub path: Option<PathBuf>` sur `MidiFile` (rempli dans `new`).
- `midi-file/src/lib.rs` : `pub mod save;`.
- `playing_scene/mod.rs` : `fn save_hands(&self)` — pending HashMap (tuple `(track_id, start, end, note, velocity, channel)` → `VecDeque<Hand>` FIFO pour doublons identiques) + closure `target` ; `hand_overrides` vide → ignoré (log info) ; `Hand::Both` → `None` (note non déplacée).
- `top_bar/mod.rs` : `close_hands_separator` appelle `this.save_hands()` **avant** de désactiver le mode.
- Gotcha midly 0.5.3 : `Smf::parse` emprunte le buffer → `let data = fs::read(src)?;` d'abord (E0716) ; `TrackEvent.delta` newtype → `.as_int()` / `u32.into()` ; `TrackEventKind::Escape(_)` existe (priorité 2).
- **À tester** : Skyfall → overlay → flip (clic G) → Échap → console `[hands] sauvegarde OK` + re-ouvrir → notes restent sur leur main.

**Vérifications (16/11)** : `cargo check -p neothesia` OK (warnings préexistants), `cargo test -p neothesia` 8/8, `cargo build --release -p neothesia` OK. Binaire lancé, test utilisateur OK (« ok cela fonctionne »).

## 🧭 Décisions figées

1. Base = Neothesia (Rust), `C:\Users\mmetr\Desktop\LocalLLM\Neothesia`. Audio = synthé interne. Barre du haut overlay.
2. **Couleurs mains (VALIDÉ 16/11, capture Synthesia)** : Non assigné = vert, Gauche = bleu, Droite = violet. Ne jamais modifier les tests.
3. Aucune modification du système de loop sans validation.
4. v2 = mode overlay sans popup, activé par le bouton icône liste de notes ; clic G = flip D↔G ; clic D = jump ; Échap = sortie + reprise.
5. Overrides par-note `HashMap<usize, Hand>` dans `SongConfig`, prioritaires sur la main de piste, survivent aux rebuilds.
6. **Assignation mains par track MIDI (VALIDÉ 16/11, précisée 17/11)** : track 0 = Droite, track 1 = Gauche, autres = non assignées — **uniquement si le fichier a ≥ 2 tracks** ; fichier 1 track = rien d'assigné (ex. `Geralt of Rivia.mid`). Références : `Adele_Skyfall.mid`, `Pokemon_Theme_Song_piano.mid`. Ne jamais modifier les tests.
7. Mode actif : surbrillance note survolée, free-play désactivé, clics sur la barre du haut ignorés (y ≤ 75).
8. Console (stderr) = canal de debug : événements `[hands]` via `log::info!`.
9. **Encodage des mains dans le MIDI = track (VALIDÉ 17/11)** : droite → track 0, gauche → track 1, non-assignée → inchangée. **Auto-save à la sortie du mode édition** (pas de bouton dédié).

## ⏭️ Prochaine étape

1. **Tester l'auto-save** : `Lancer Neothesia.bat` → Skyfall → mode overlay → flip quelques notes (clic G) → Échap → console `[hands] sauvegarde OK` + re-ouvrir → notes restent sur leur main (track 0/1).
2. Commit (dès que git redevient dispo) : `git add -A; git commit -m "v2 overlay séparateur de mains + couleurs Synthesia + logging [hands]"`.
3. Améliorations loop (ticks, multi-régions, pré-roll, compteur) en attente de validation.

## ⚠️ Problèmes connus / questions ouvertes

- `cargo check --workspace` casse sur `ffmpeg-sys-next` (hors-ligne) → toujours `-p neothesia`.
- Warnings préexistants (`main.rs:261`, `resources.rs`) non bloquants. Latence audio non gérée.

## 🔧 Environnement

Windows 10 (10.0.19045) · PowerShell 5.1 · rustc/cargo 1.100.0 (vérifiés ce jour via `~/.cargo/bin`, hors PATH de la session) · VS Build Tools 2022 · hors-ligne · git **hors PATH** · wgpu 30 + winit 0.30 · édition 2024 · workspace 11 crates.
