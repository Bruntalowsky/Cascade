# Plan — Séparateur dynamique
Critère de fin : poser un split, déplacer sa coupure, voir les notes suivantes changer de main, Continuer → MIDI correct dans MidiEditor.

- [x] 1. song.rs : HandSplit, hand_splits, split_hand, effective_hand, effective_hands, add/set/remove + tests (cargo test -p neothesia)
- [x] 2. Waterfall : reçoit &[Hand] ; apply_hands_separator utilise effective_hands. Supprimer l'ancien calcul override/piste.
- [x] 3. Flip au clic et save_hands utilisent effective_hand (supprimer les calculs dupliqués).
- [x] 3b. Clavier : hand_lookup (song.rs) + set_hand_lookup (keyboard.rs) ; compteur de miss.
- [x] 4. Fonction partagée temps → y ; dessin des zones et lignes de split.
- [x] 5. Bouton « Fractionner ici » + touche S.
- [x] 6. Glisser la coupure ; clic D sur la ligne = suppression.
- [x] 7. Continuer / Annuler (copie de l'état à l'ouverture).
- [ ] 8. Vérification utilisateur (STOP).