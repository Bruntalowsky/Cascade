# Plan — Overlay : validation double-clic + navigation drag vertical

Plan précédent (« Séparateur dynamique » + « Corrections P1–P3 ») : terminé et validé utilisateur (17/11) — voir git log.

Workflow par étape : `cargo check -p neothesia` → `git add -A; git commit` → update `docs/CARTE.md`.

Critère de fin : dans le mode mains, clic-gauche + glisser **vers le bas** sur une zone vide (sans note) fait avancer la chanson (bas = plus tard, haut = avant, lecture reprise au relâcher) ; double-clic gauche valide l'assignation gauche/droite des notes suivantes ; l'overlay ne se ferme que par clic sur son bouton.

- [x] 1. `playing_scene/mod.rs` : champs `hands_mode_nav: Option<f32>` (dernier y) + `hands_mode_last_release: Option<(Instant, bool /*déplacé*/)>` ; fonction partagée `vertical_scrub(this, ctx, last_y, new_y)` : `t = time_without_lead_in() + (new_y − last_y)/|animation_speed|` (px/s = |speed|, cf. `time_to_y`), clamp [0, `length()`], `player.set_time(t)` + `keyboard.reset_notes()` + log `[hands] nav` (cargo check -p neothesia)
- [x] 2. `playing_scene/mod.rs` `window_event` (bloc mode mains) : LMB press sur zone neutre (y > 75, pas sur ligne de split, pas sur note hover) → `hands_mode_nav = Some(cursor.y)` ; `cursor_moved` pendant `nav` → `vertical_scrub` puis `nav = Some(cursor.y)` ; LMB release → `nav = None`. La ligne de split et le flip note gardent la priorité (supprimer l'ancien comportement « clic neutre = rien ») (cargo check -p neothesia)
- [x] 3. `playing_scene/mod.rs` : double-clic = 2ᵉ LMB release sur zone neutre sans déplacement dans les 350 ms → **valide l'assignation** : `save_hands` (persiste les mains des notes suivantes, même code que « Continuer ») **sans quitter le mode** ; ignoré si ligne de split ou note hoverée. La fermeture reste réservée au bouton « Continuer » (supprimer toute autre fermeture) (cargo check -p neothesia)
- [x] 4. `cargo build --release` + log : drag vers le bas → `t` augmente ; double-clic → log `[hands]` save sans sortie du mode (cargo build --release)
- [ ] 5. Vérification utilisateur (STOP) — overlay : drag vertical = navigation fluide ; double-clic zone vide = assignation validée (MIDI correct dans MidiEditor) ; fermeture uniquement par le bouton.

## Hors périmètre
- Drag vertical dans la scène principale (elle n'a aujourd'hui que le scrub horizontal de la barre de progression) — à demander explicitement si souhaité.
