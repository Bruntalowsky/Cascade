# INDEX

| Fichier | Rôle |
|---|---|
| INDEX.md | Ce fichier |
| PROBLEME.md | Énoncé du problème, étapes essayées, hypothèse, question |
| PLAN.md | Plan « Overlay modes lecture » (5/5 validé) |
| ETAT.md | État du projet |
| CARTE.md | Carte du code / mémoire projet |
| diff.patch | Diff complet de la feature (add40fc~1..HEAD, neothesia/) |
| neothesia/src/scene/playing_scene/track_modes_overlay.rs | Code des 2 boutons d'overlay, incluant le fix `.id(...)` (l.54) |
| neothesia/src/scene/playing_scene/mod.rs | Point d'appel : `track_modes_overlay::overlay(self, ctx)` (l.1057), après `TopBar::update`, avant `render_nuon` |
| neothesia/src/scene/playing_scene/midi_player.rs | Lit `config.player` à chaque event (l.84) → bascule à la volée |
| neothesia/src/song.rs | `PlayerConfig` (Mute/Auto/Human) et `config.tracks` |
| nuon/lib.rs | Crate d'UI : `gen_id` l.1239, `Id::hash` l.115, `ui.hovered` l.296, `is_mouseover` l.948 — cause racine |

## Non copiés
- `nuon/src/lib.rs` est copié entier sous `nuon/lib.rs` (1 fichier, ~1400 lignes).
- `docs/index.md`, `docs/pages/`, `assets/` : non pertinents.
- `REVIEW_METRONOME/` (dossier antérieur, abandonné, déjà supprimé du disque).
