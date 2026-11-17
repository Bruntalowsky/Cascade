# Plan — Persister les sections entre sessions (sidecar JSON)
Critère de fin : créer une section, quitter et rouvrir la chanson → la section est là (cadre + frise), et sa boucle fonctionne.

Choix : JSON sidecar `<stem>.neothesia.json` à côté du .mid (ne modifie pas l'original). Sections stockées en temps musical, déjà sérialisables.

- [ ] 1. `neothesia/Cargo.toml` : ajouter `serde` (derive) + `serde_json` (workspace) ; `song.rs` : derive `Serialize`/`Deserialize` sur `Section` + struct wrapper `SectionFile { sections: Vec<Section> }` + tests (cargo test -p neothesia).
- [ ] 2. Nouveau module `sections_io.rs` : `sections_path(midi_path) -> PathBuf` (`<stem>.neothesia.json`), `load_sections(path) -> Vec<Section>` (introuvable/illisible → vide, log), `save_sections(path, &[Section])` (erreur → log, pas de panique) + tests fichier temporaire (cargo test -p neothesia).
- [ ] 3. Chargement à l'ouverture : dans la création de `PlayingScene` (après `self.sections` initialisé), charger le sidecar si présent via `player.song().file.path`.
- [ ] 4. Sauvegarde à la modification : dans `add_section` et `remove_section` (`top_bar/mod.rs`), appeler `save_sections` avec le chemin du .mid (si dispo) après la mise à jour de `sections`.
- [ ] 5. Vérification utilisateur (STOP) — créer 2 sections, Quitter, rouvrir la même chanson : sections présentes (cadre + frise) ; activer la loop : elle reboucle bien sur la section.

## Hors périmètre
- Sauvegarder l'état de la boucle active (quel bouton orange) — à rediscuter si voulu.
- Mains/splits dans le JSON (déjà gérées dans le .mid).
