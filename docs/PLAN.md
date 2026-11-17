# Plan — Affiner sections/loops : zone neutre + mesures + snap
Critère de fin : les notes s'arrêtent à la ligne de trigger (verte, au-dessus du clavier) ; les trames de mesure MIDI sont visibles en gris clair ; les bornes de section se snapent sur la mesure la plus proche.

- [ ] 1. `waterfall/pipeline/mod.rs` + `shader.wgsl` : ajouter `trigger_offset: f32` à `TimeUniform` (Rust + WGSL) ; dans `vs_main`, positionner les notes à `keyboard_y - time_uniform.trigger_offset` ; exposer `set_trigger_offset`. (`cargo check -p neothesia`)
- [ ] 2. `playing_scene/mod.rs` : passer `trigger_offset = 100.0` au waterfall (init + resize) ; ajuster `time_to_y` pour inclure l'offset ; vérifier `draw_sections` clip toujours à `keyboard_top` (inchangé). (`cargo check -p neothesia`)
- [ ] 3. `note_labels/mod.rs` : ajuster `self.pos` pour inclure le trigger_offset (étiquettes alignées sur la ligne de trigger). (`cargo check -p neothesia`)
- [ ] 4. Vérifier que les trames de mesure (GuidelineRenderer) sont actives : config `horizontal_guidelines` = true, `update_horizontal_guidelines` appelé dans `update()` ; ajuster la position des trames si nécessaire. (`cargo check -p neothesia`)
- [ ] 5. `top_bar/mod.rs` → `add_section` : snap de `t` sur la mesure la + proche dans `player.song().file.measures` (recherche binaire). (`cargo test -p neothesia`)
- [ ] 6. Vérification utilisateur (STOP) — notes s'arrêtent au-dessus du clavier, trames visibles, bornes snapées sur mesures.

## Hors périmètre
- Drag des bornes de section.
- Sauvegarde des sections dans le MIDI.
- TimeSignature ≠ 4/4 (les mesures sont calculées en 4/4 par midi-file).
