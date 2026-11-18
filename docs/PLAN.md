# Plan — Interface tablette : bouton Practice + Play central

Critère de fin : menu principal = Select File / Practice / gros Play central / Settings / Exit ; le bouton « pistes » bas-droite n'existe plus ; Practice ouvre la page de sélection de pistes qui garde son bouton Play ; Play accessible aussi depuis cette page ; `cargo check -p neothesia` OK.

- [ ] 1. `locals.rs` : ajouter `practice()` dans `pub mod menu` (en : "Practice", pl : "Ćwiczenia") + `cargo check -p neothesia`
- [ ] 2. `menu_scene/mod.rs` `main_page_ui` : insérer le bouton « Practice » (w=450) entre Select File et le gros Play central (h=110, w=450) qui appelle `state::play` ; puis Settings, Exit. `cargo check -p neothesia`
- [ ] 3. `menu_scene/mod.rs` `main_page_ui` : supprimer le bouton « pistes » (note_list_icon, bas-droite) ; garder freeplay + Play bas-droite. `cargo check -p neothesia`
- [ ] 4. `tracks.rs` : vérifier que le Play bas-droite reste présent et fonctionnel (déjà le cas, pas de code si OK) ; `cargo check -p neothesia`
- [ ] 5. Vérification utilisateur (STOP) — layout menu principal (Select File / Practice / gros Play / Settings / Exit), Practice ouvre la page pistes avec Play, Play fonctionne des 2 pages.

## Hors périmètre
- Bouton freeplay (balloon) — conservé tel quel.
- Mode tablette complet (tailles de touch, zones élargies).
- Raccourcis clavier inchangés (Tab/Enter/S/T/F).
