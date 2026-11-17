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
- [x] 8. Vérification utilisateur (STOP) — overlay + boutons confirmés OK.

# Plan — Corrections (17/11)
Workflow par étape : `cargo check -p neothesia` → `git add -A; git commit` → update `docs/CARTE.md`.

## P1 — Pas de son (soundfont introuvable, os error 2)
Cause : `resources.rs` Windows = `./default.sf2` relatif au CWD, pas à l'exé.

- [x] 1. log::info! du chemin soundfont résolu (synth_backend.rs run(), couv. 2 adapters) ; à relancer pour lire le log
- [x] 2. default_sf2() Windows CWD-indépendant : 1ʳᵉ qui existe parmi current_exe().parent()/default.sf2, ./default.sf2, CARGO_MANIFEST_DIR/../default.sf2 (resources.rs)
- [x] 3. Vérif : relancer, lire un MIDI, son OK, plus d'os error 2 (confirmé utilisateur 17/11)

## P2 — Overlay mode mains
- [x] 4. Confirmé OK (capture utilisateur) — marque vert dans CARTE.md, pas de code

## P3 — Barre de coupure : disparaît au clic, non dragable
Cause à confirmer : clic rate la bande 6 px (→ flip/jump note), ou clic D la supprime.

- [ ] 5. log::info! "[hands] …" dans chaque branche du bloc mode mains (drag start, cursor_moved, suppression, flip, jump) ; repro + lecture du log
- [ ] 6. Fix : clic G sur la ligne ne supprime jamais (seul clic D) ; bande 6→12 px ; snap pitch_at_cursor ; ligne redessinée à la nouvelle x ; drag reseté seulement par left_mouse_released
- [ ] 7. Vérif : clic G sur ligne = drag (pas suppression) ; glisser = coupure suit + mains changent ; clic D = suppression ; flip hors ligne OK
