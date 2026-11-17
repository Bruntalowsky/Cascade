# Plan — Loops : délai + tempo + rappel frise + opacité sections
Critère de fin : en loop, 2 s de silence entre la fin et la reprise de la section ; le BPM du MIDI est affiché à côté du % de vitesse ; la frise de progression montre les sections en bandes colorées ; les sections sont encore plus discrètes (opacité divisée par 2).

- [x] 1. `midi-file/src/tempo_track.rs` : ajouter `pub fn initial_bpm(&self) -> f64` (BPM = 60_000_000 / tempo µs de la 1re event, défaut 120) + test `#[cfg(test)]` (cargo test -p midi-file).
- [x] 2. `top_bar/mod.rs` : afficher `« N BPM »` (arrondi) à côté du label `« % »` dans le contrôle de vitesse (`panel_speed`, ~ligne 211).
- [x] 3. `playing_scene/mod.rs` : champ `loop_gap: Option<Duration>` ; dans `update_midi_player`, au wrap poser `loop_gap = 2 s` ; tant que `loop_gap > 0`, décrémenter de `delta` et ne PAS avancer le player (silence), puis relancer.
- [x] 4. `top_bar/mod.rs` → `proggress_bar_bg` : après les trames, tracer une bande par section (`x_start..x_end` = start/end / length × w) en même couleur alternée qu'en zone principale.
- [x] 5. `playing_scene/mod.rs` → `draw_sections` : opacité fill 0.05 → 0.025, border 0.25 → 0.125.
- [x] 6. Vérification utilisateur (STOP) — validé user (18/11) : 2 s de silence entre loops, BPM visible, bandes de sections dans la frise, sections plus discrètes.

## Hors périmètre
- Gap avant la section (le gap est posé APRÈS la fin, avant la reprise).
- Tempo variable (un seul BPM affiché = celui du début du fichier).
