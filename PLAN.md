# Plan — Overlay modes lecture (Playing scene)
Critère de fin : sur la page de jeu, un bouton s'affiche à gauche (track 0) et un à droite (track N-1) ; chaque bouton alterne entre 2 états — « Play Along » (la lecture de la piste attend l'input clavier pour continuer) et « Auto Play » (la lecture continue) ; un tap bascule l'état, et la couleur du bouton change pour s'y retrouver ; le comportement audio suit immédiatement. Le menu Practice reste en place pour l'instant.

- [ ] 1. `song.rs` / `midi_player.rs` : confirmer que `TrackConfig.player` (enum `Mute/Auto/Human`) couvre Auto + Human sans ajout ; `Human` = Play Along, `Auto` = Auto Play (relecture de la dispatch). (cargo check -p neothesia)
- [ ] 2. `playing_scene/track_modes_overlay.rs` (nouveau) : module nuon — 1 bouton à gauche (track 0) + 1 à droite (track N-1), chacun (w=160, h=50) ; 2 états : « Play Along » et « Auto Play » ; tap = bascule l'état ; couleur distincte par état (Auto Play = vert, Play Along = cyan) pour s'y retrouver ; y ≈ centre, x = 12 et x = win_w−12−W ; retourne `TrackModeToggled { track_id, new_mode }`. (cargo check -p neothesia)
- [ ] 3. `playing_scene/mod.rs` : instancier l'overlay, le rendre dans `ui()`, traiter l'event → écrire `song.config.tracks[track_id].player = new_mode` + signal au player (choisir le point d'injection dans midi_player : relecture à la même position). (cargo check -p neothesia)
- [ ] 4. Build release : `taskkill //F //IM neothesia.exe` puis `cargo build --release -p neothesia`, copier `target/release/neothesia.exe` → `Release/neothesia.exe`. Commit + CARTE.md.
- [ ] 5. Vérification utilisateur (STOP) — page de jeu : 2 boutons (1/g + 1/d) ; tap → bascule Auto↔Play Along avec changement de couleur ; Play Along = la piste attend la touche clavier, Auto Play = lecture continue.

## Hors périmètre
- Bouton Mute dans l'overlay (supprimé de cette version).
- Supprimer le menu Practice (demande future).
- Plus de 2 pistes (track 0 et track N-1 uniquement).
