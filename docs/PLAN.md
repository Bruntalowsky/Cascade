# Plan — Métronome / clicker

Critère de fin : dans le mode playing, un bouton icône (Metro.png) sur la barre du haut cycle le volume au clic (0 → 33 → 66 → 100 %), l'icône est grisée à 0 % ; actif, il claque en rythme au BPM du morceau (× vitesse), click fort sur le temps fort, plus faible sur les autres temps de la mesure (signature du MIDI, défaut 4/4).

Hypothèses (à valider) :
- Le click suit la tête de lecture du player : silencieux en pause.
- Son via le synth (oxi) existant : note courte sur un canal dédié, vélocité forte > faible — pas de sample dédié.

- [x] 1. `midi-file/src/tempo_track.rs` : getter pub des `TempoEvent` + helper `bpm_at(durée)` (binary search existante) + tests (`cargo test -p midi-file`)
- [ ] 2. `midi-file/src/file.rs` : signature temporelle (1ʳᵉ `MetaMessage::TimeSignature`, défaut 4/4) exposée sur `MidiFile` + test (`cargo test -p midi-file`)
- [ ] 3. `playing_scene/mod.rs` : état métronome (niveau 0/33/66/100, temps courant, prochain tick) + tick dans `update()` : durée d'un temps = 60 / BPM(t) × vitesse ; click fort si temps % beats == 0, sinon faible ; via `MidiPlayer::play_note` (canal 9 dédié, vélocité selon niveau, NoteOff ~100 ms après)
- [ ] 4. `top_bar/mod.rs` : bouton 30×30 `panel_right` avec icône image `assets/Metro.png` (pattern `include_bytes!` + `NuonRenderer::add_image` + `nuon::image` du logo menu) ; clic = cycle du niveau ; icône grisée à 0 % (opacité nuon, sinon quad semi-transparent superposé)
- [ ] 5. `cargo check -p neothesia` + `cargo build --release`
- [ ] 6. Vérification utilisateur (STOP) — bouton visible, cycle de volume audible (0/33/66/100), icône grisée à 0, rythme fort/faible au bon tempo

## Hors périmètre
- Réglage du BPM / signature par l'user.
- Metronome hors mode playing (menu, etc.).
- Sample de click dédié.
