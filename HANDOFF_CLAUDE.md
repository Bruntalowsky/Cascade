# HANDOFF — Neothesia : plan « Overlay modes lecture » (TERMINÉ + VALIDÉ)

## Statut
- Plan docs/PLAN.md : 5/5 [x], validé utilisateur. Arborescence git propre (aucun fichier modifié).
- Commits : b36633a (fix bouton gauche, validé) -> 3da23cb (nettoyage DEBUG_2/).
- Exe Release/neothesia.exe = build final (12 777 472 o), prêt tablette.

## Ce que fait la feature (page de jeu)
- 2 boutons d'overlay : GAUCHE = piste 0, DROITE = piste N-1. Chacun bascule entre
  Auto Play (lecture continue) <-> Play Along (attend la touche). Tap = toggle.
- Couleur par état : Auto = vert [46,184,74], Play Along = cyan [0,172,190], hover [90,90,90].
- Bascule appliquée AUX NOTES SUIVANTES (pas de relecture forcée) — effet naturel de midi_player.

## Fichiers
- neothesia/src/scene/playing_scene/track_modes_overlay.rs (NOUVEAU, ~75 lignes) - pub fn overlay(this, ctx) :
  positions [(0, 12.0), (last, win_w-12-170)], y = win_h/2-27. nuon::button().id(...).pos().size(170,54).color().hover_color().border_radius([10;4]).label().build(&mut this.nuon) -> si cliqué, écrit config.tracks[idx].player.
- neothesia/src/scene/playing_scene/mod.rs - mod track_modes_overlay; (l.82) ; appel track_modes_overlay::overlay(self, ctx); (l.1057) APRES TopBar::update(self, ctx) et AVANT super::render_nuon(...).
- neothesia/src/song.rs - PlayerConfig (Mute/Auto/Human, Copy+PartialEq) (l.10) ; config.tracks: Vec<...> avec .player.
- neothesia/src/scene/playing_scene/midi_player.rs - lit config.player A CHAQUE EVENT (l.84) : bascule à la volée.

## PIGE NUON (cause du bug « bouton gauche inactif », FIXE)
- Button::gen_id (nuon/src/lib.rs l.1239) : si pas d'.id(...), l'ID = Id::hash(label).
  -> Deux boutons MEME label (« Auto Play ») = MEME ID ; ui.hovered est unique (l.296) ; le
  premier construit avale le PressEnd du second -> l'autre ne cliquait jamais.
- FIX : .id(nuon::Id::hash(format!("track_mode_{}", idx))) -> ID stable distinct par index de piste.
  (.id accepte impl Into<Id>, Id::hash(v: impl Hash) existe.)
- Vérifié au log (debug, puis retiré) : hovered/active distincts par piste.

## Autres pièges nuon (à retenir)
- Color : QUE From<[u8;3]> / From<[f32;4]> / From<[u8;4]> - PAS [f32;3] (l.37-53).
- is_mouseover (l.948) est gateé par le scissor rect courant -> l'overlay est appelé direct sur self.nuon (pas dans un scissor), donc OK.
- Ui::done() (l.372) : active survit tant que le widget est reconstruit chaque frame (c'est le cas).

## Contraintes / préférences invariables
- Réponse FRANAIS, <=5 lignes « changement -> raison », pas de blabla.
- cargo check -p neothesia pour valider le dev. Ne JAMAIS modifier les tests.
- Après étape validée : git add -A; git commit -m "<step>" + mise à jour docs/CARTE.md.
- taskkill //F //IM neothesia.exe AVANT cargo build --release -p neothesia (exe verrouillé).
- cargo check ne produit PAS l'exe -> après changement UI : cargo build --release -p neothesia +
  cp target/release/neothesia.exe C:\Users\mmetr\Desktop\LocalLLM\Release\neothesia.exe (sinon « ancienne interface »).
- /review UNIQUEMENT si demandé explicitement. Test MIDI de réf : midi-file/Adele_Skyfall.mid.

## Hors périmètre (pas fait)
- Bouton Mute dans l'overlay. Supprimer le menu Practice. Support >2 pistes (actuel : 1 bouton/piste extrême).
