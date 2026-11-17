# Plan — Sections / Loops multiples
Critère de fin : créer une section (bouton vert), la voir encadrée (orange/vert 50 %), la boucler (bouton jaune), la supprimer (bouton rouge ✕) — plusieurs sections coexistent.

- [x] 1. song.rs : `Section { start, end }` + CRUD (add, remove_at, visible_section) + tests (`cargo test -p neothesia`) — commit `5629ef5`
- [x] 2. Rendu : cadres des sections dans `playing_scene/mod.rs` (quad outlines orange/vert alternés, opacity 50 %, pleine hauteur waterfall) — commit `b4a7f9d`
- [x] 3. Bouton « Section » (vert, overlay) : marquage continu — chaque clic pose une borne (ligne jaune) ; la borne précédente ferme la section (1er clic = borne seule, 2e = section 1, 3e = section 2…) — VALIDÉ user, commit `c066d6a`
- [x] 4. Bouton « Loop » (jaune) : active/désactive la boucle de la section visible — remplace l'ancien looper unique + STOP test user — commit `a0f6ec3`
- [x] 5. Bouton « ✕ » (rouge) : supprime la section visible — `most_visible` (plus grand overlap, sans seuil) — VALIDÉ user
- [x] 6. Vérification utilisateur finale (STOP) — VALIDÉ user (loop = borne de début la + proche du clavier, bouton orange actif, ✕ multi-sections) — **PLAN TERMINÉ**

## Hors périmètre
- Drag des bornes de section (plus tard).
- Sauvegarde des sections dans le MIDI (plus tard).
- Multi-sélection de sections.
