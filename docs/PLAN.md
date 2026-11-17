# Plan — Affiner sections/loops : zone neutre + mesures + snap
Critère de fin : les notes s'arrêtent à la ligne de trigger (verte, au-dessus du clavier) ; les trames de mesure MIDI sont visibles en gris clair ; les bornes de section se snapent sur la mesure la plus proche.

- [x] 1. `waterfall/pipeline/mod.rs` + `shader.wgsl` : ajouter `trigger_offset: f32` à `TimeUniform` (Rust + WGSL) ; dans `vs_main`, positionner les notes à `keyboard_y - time_uniform.trigger_offset` ; exposer `set_trigger_offset`. (commit `ffc4505`)
- [x] 2. `playing_scene/mod.rs` : passer `trigger_offset = 100.0` au waterfall (init + resize) ; ajuster `time_to_y` pour inclure l'offset ; vérifier `draw_sections` clip toujours à `keyboard_top` (inchangé). (commit `05150da`)
- [x] 3. `note_labels/mod.rs` : ajuster `self.pos` pour inclure le trigger_offset (étiquettes alignées sur la ligne de trigger). (commit `a88ab15`)
- [x] 4. Vérifier que les trames de mesure (GuidelineRenderer) sont actives : config `horizontal_guidelines` = true, `update_horizontal_guidelines` appelé dans `update()` ; ajuster la position des trames si nécessaire. (commit `7c75d9a`)
- [x] 5. `top_bar/mod.rs` → `add_section` : snap de `t` sur la mesure la + proche dans `player.song().file.measures` (recherche binaire) + `snap_to_measure` + tests. (commit `fced782`)
- [ ] 6. Vérification utilisateur (STOP) — notes s'arrêtent au-dessus du clavier, trames visibles, bornes snapées sur mesures.

## Hors périmètre
- Drag des bornes de section.
- Sauvegarde des sections dans le MIDI.
- TimeSignature ≠ 4/4 (les mesures sont calculées en 4/4 par midi-file).
