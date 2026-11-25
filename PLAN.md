# Plan — Tactile edit mode (zone de coupure + double-tap)
Critère de fin : sur tablette, en mode edit, glisser la coupure se saisit sans précision (bande tactile large, visuel inchangé), et un double-tap sur une zone neutre valide l'assignation des mains comme le double-clic souris.

- [x] 1. mod.rs : élargir la zone de saisie de la ligne de split — `split_line_at` passe de `abs(x - line_x) > 6.0` à une constante `SPLIT_HIT_HALF_WIDTH = 20.0` (≈ bande de 40 px comme la référence verte). Aucun changement visuel (la ligne reste 4 px). (cargo check -p neothesia)
- [x] 2. mod.rs : double-tap valide — la détection « double » exige aujourd'hui `moved == false`, mais au doigt le 2ᵉ tap se pose quelques px plus loin → `cursor_moved()` passe `moved` à true → jamais validé. Remplacer le booléen `hands_mode_nav_moved` par un seuil de distance : `moved = |y_relâche − y_appui| > 10.0` (micro-dérive du doigt ≠ drag). Étendre la fenêtre de 350 ms à 500 ms (double-tap tactile plus lent). (cargo check -p neothesia)
- [ ] 3. Build release (`taskkill //F //IM neothesia.exe` puis `cargo build --release -p neothesia`), copier `target/release/neothesia.exe` → `Release/neothesia.exe`. Commit + CARTE.md.
- [ ] 4. Vérification utilisateur (STOP) — tablette : saisir la coupure du doigt dans la bande large et la glisser ; double-tapper une zone neutre → assignation validée (fichier MIDI écrit, toast/confirmation actuelle).

## Hors périmètre
- Agrandir visuellement la ligne de split (l'utilisateur veut « visuellement, pas de changement »).
- Modifier le drag de navigation vertical (fonctionne déjà).
