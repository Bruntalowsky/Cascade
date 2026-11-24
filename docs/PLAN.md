# Plan — Zone de trigger selon le mode

Critère de fin : en mode jeu, la ligne de trigger est le trait rouge au contact du clavier (aucune zone décalée) ; en mode édition (assignation de mains / Loop), la seconde barre et le décalage de la zone de notes au-dessus du clavier réapparaissent.

Rappel état actuel : `TRIGGER_OFFSET = 100.0` px appliqué partout (`trigger_line_pos`, `time_to_y`, shader `set_trigger_offset`, guidelines/labels) — même en mode jeu. Mode édition = `top_bar.hands_separator_active`.

- [x] 1. `playing_scene/mod.rs` : `trigger_line_pos(keyboard, offset)` + helper `current_trigger_offset()` (`TRIGGER_OFFSET` si mode édition, `0.0` sinon) ; `new()` passe 0. `cargo check -p neothesia`
- [x] 2. `playing_scene/mod.rs` : `time_to_y` et `hands_mode_note_rect` prennent l'offset en paramètre (supprimer la const dans les calculs) ; `cargo check -p neothesia`
- [x] 3. `playing_scene/mod.rs` : fonction partagée `apply_trigger_layout(ctx)` = `set_trigger_offset(offset)` + rebuild guidelines + reposition labels (regrouper le bloc de `update()`), appelée à chaque frame dans `update()` ; `cargo check -p neothesia`
- [x] 4. `top_bar/mod.rs` + `mod.rs` : à chaque bascule de mode (ouvrir / fermer / annuler le séparateur) appeler `apply_trigger_layout` ; le trait rouge de trigger est dessiné **uniquement** en mode édition ; `cargo check -p neothesia`
- [x] 5. `cargo build --release`
- [x] 6. Vérification utilisateur (STOP) — mode jeu : notes arrivent jusqu'au clavier, pas de 2ᵉ barre ; mode édition : barre + zone décalée visibles, trigger au-dessus du clavier

## Hors périmètre
- **Métronome : plan abandonné** (ne fonctionne pas, on y reviendra plus tard). Le code existant reste en place.
- Raccourci clavier ou bouton dédié pour basculer le décalage.
