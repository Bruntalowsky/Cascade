# Plan — Son en mode editor (A+B)
Critère de fin : en mode mains, la mélodie continue de jouer pendant toute l'édition (A) et chaque note cliquée pour la flipper « sonne » en aperçu court, audible et distincte de la mélodie (B) ; fermer le panneau restaure l'état normal.

- [x] 1. midi_player.rs : méthodes `preview_note_on` / `preview_note_off` sur canal 15 dédié (aperçu distinct de la mélodie) — `cargo check -p neothesia`
- [ ] 2. mod.rs : champ `hands_blip: Option<(key, reste)>` ; au flip (LMB sur note) → NoteOn vel 80 + blip 150 ms ; dans `update()` compte à rebours par `delta` → NoteOff (pas de timer dans la couche son) — `cargo check -p neothesia`
- [ ] 3. top_bar/mod.rs : supprimer la pause à l'entrée du mode mains et le `pause_resume`/`reset_notes` dans close/cancel (supprimer l'ancien champ `hands_was_playing`) — `cargo check -p neothesia`
- [ ] 4. `taskkill` + `cargo build --release`
- [ ] 5. Vérification utilisateur (STOP) — mélodie audible pendant l'édition, note qui sonne au clic-flip, fermeture/annulation sans effet de coupure.

## Décisions
- Blip B : NoteOn vel 80 puis NoteOff après 150 ms, via le `delta` de `update()` (pas de timer dans `OutputConnection`, envoi synchrone mpsc).
- Canal 15 (dédié) pour l'aperçu, afin de le distinguer des canaux des pistes.
- A : la mélodie avance simplement en mode mains ; plus de pause/reset à l'entrée.

## Hors périmètre
- Changement de durée/volume du blip (ajuster 150 ms / vel 80 si besoin après test).
