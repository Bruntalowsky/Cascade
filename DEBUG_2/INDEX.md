# DEBUG_2 — bouton overlay de GAUCHE inactif

Fichier → rôle :
- neothesia/src/scene/playing_scene/track_modes_overlay.rs : code des 2 boutons de mode de lecture (track 0 à gauche / track N-1 à droite) ; contient le `.id(Id::hash("track_mode_{idx}"))` et le NOUVEAU log de debug émis sur `mouse_pressed` (idx, rect, curseur, hovered, active).
- neothesia/src/scene/playing_scene/top_bar/mod.rs : top bar (boutons tactiles, Play, tempo, métronome) ; appelle `nuon::button()`/`click_area` — à inspecter si un autre widget consomme le même `ui.hovered`/`active` avant l'overlay.
- neothesia/src/scene/mod.rs : `handle_nuon_window_event` (l.248, injecte les events souris/curseur dans `nuon::Ui`) et `render_nuon` (l.261, rendu + `ui.done()`) ; chemin de propagation des events vers les boutons.
