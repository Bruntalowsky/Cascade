# Plan — Zone de trigger : décalage uniquement en mode assignation de mains
Critère de fin : en mode jeu (même avec des sections/loops existantes), la zone de
trigger est posée au bord haut du clavier visuel ; le décalage de 100 px n'apparaît
que lorsque l'assignation de mains est active.

- [x] 1. playing_scene/mod.rs : `is_edit_mode()` ne renvoie plus QUE `is_hands_separator_active()`
       (supprimer `loop_active()`, `!sections.is_empty()`, `section_pending_start`)
       + MAJ des commentaires + cargo check -p neothesia
- [x] 2. Build release (taskkill + cargo build --release -p neothesia + copie Release/)
       + commit + CARTE.md
- [ ] 3. Vérification utilisateur (STOP) — mode jeu : zone au clavier malgré les sections ;
       activer les mains : zone décalée de 100 px.

## Décisions
- Seul le mode mains (assignation) déclenche le décalage ; sections/loops ne le font plus
  (pose de sections/loops se fait naturellement en navigation au doigt).