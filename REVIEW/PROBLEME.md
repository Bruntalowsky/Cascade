# Problème
Sur la page de jeu, l'overlay de modes de lecture dispose de 2 boutons (piste 0 à gauche, dernière piste à droite), chacun devant basculer entre « Auto Play » et « Play Along ». Le bouton de droite fonctionnait ; le bouton de gauche ne réagissait jamais au clic, même après re-compilation. Problème identifié et corrigé (commit b36633a) ; le présent dossier documente la cause racine pour analyse externe.

# Étape du plan
Plan « Overlay modes lecture » — TERMINÉ et validé (5/5). Étape concernée : « les 2 boutons indépendants + même fonction + bascule à la volée ».

# Ce qui a été essayé
- Log de debug avant `nuon::button()` dans la boucle `positions` : le premier bouton montrait `hovered`/`active` au lieu du second → le second ne recevait jamais `PressEnd`
- Fix : `.id(nuon::Id::hash(format!("track_mode_{}", idx)))` → ID stable distinct par index de piste (track_modes_overlay.rs l.54) → validé utilisateur, les deux boutons fonctionnent

# Hypothèses
- (Confirmée) `Button::gen_id` (nuon/src/lib.rs l.1239) : sans `.id(...)`, l'ID est dérivé du label (`Id::hash(label)`). Deux boutons au même label (« Auto Play ») partagent le même ID ; `ui.hovered` est unique (l.296) ; le premier widget construit avale le `PressEnd` du second.

# Question précise
Le fix `.id()` explicite est-il la pratique recommandée dans nuon pour des boutons multiples de même label, ou faut-il corriger le comportement par défaut de `gen_id` (ex. suffixe positionnel) ?
