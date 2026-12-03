# Plan — Overlay modes lecture (Playing scene)
Critère de fin : sur la page de jeu, un bouton à gauche (track 0) et un à droite (track N-1) ;
chaque bouton alterne entre « Play Along » et « Auto Play » ; tap = bascule, couleur distincte
(Auto Play vert / Play Along cyan) ; le comportement audio suit immédiatement.

- [x] 1. song.rs / midi_player.rs : confirmer PlayerConfig couvre Auto+Human (FAIT — lecture seule).
- [x] 2. track_modes_overlay.rs (nouveau) : 1 bouton g + 1 bouton d, 170×54, 2 états,
       couleur par état, y≈centre, x=12 / x=win_w−12−W, toggle. (cargo check OK)
- [x] 3. playing_scene/mod.rs : `mod track_modes_overlay;` + appel après `TopBar::update`,
       avant `render_nuon` → écrit `config.tracks[idx].player`. (cargo check OK)
- [x] 4. Build release + copie Release/neothesia.exe. Commit + CARTE.md.
- [x] 5. Vérification utilisateur (STOP) — VALIDÉ : 2 boutons, tap bascule, couleur change, audio suit.

## Décisions
- 1 bouton / piste extrême (pas 2) ; 2 états ; tap = toggle ; couleur distincte par état.
- Auto Play = lecture continue (`PlayerConfig::Auto`) ; Play Along = attend la touche (`PlayerConfig::Human`).
- Bascule appliquée aux notes suivantes (pas de relecture) — comportement naturel de midi_player.
- Mute **hors périmètre** cette version.

## Pièges
- nuon `Color` : QUE `From<[u8;3]>` / `[f32;4]` / `[u8;4]` — PAS `[f32;3]` → couleurs en `[u8;3]`.
- Overlay construit sur `this.nuon` **après** `TopBar::update` (qui remplace `Ui` par `Ui::new()`), **avant** `render_nuon`.

## Hors périmètre
- Bouton Mute dans l'overlay.
- Supprimer le menu Practice.
- Plus de 2 pistes.
