# Plan — Accords déduits par mesure
Critère de fin : ouvrir un MIDI sans accords, voir Am, F, C, G affichés sur les mesures du waterfall, et l'accord courant en grand ; plausible sur Adele_Skyfall.mid.

- [ ] 1. song.rs (ou chords.rs) : ChordSpan{start,end,name}, détection (profil de classes de hauteur, gabarits, bonus basse) + NOUVEAUX tests (A-C-E + basse La → "Am", F-A-C → "F", C-E-G → "C", G-B-D → "G") (cargo test -p neothesia)
- [ ]  Stop et /review
- [ ] 2. Song : champ chords calculé au chargement ; canal 9 exclu ; fenêtres = file.measures.
- [ ] 3. Lissage + fusion des spans identiques + test.
- [ ] 4. Affichage : labels sur les lignes de mesure (fonction partagée temps → y), spans visibles seulement.
- [ ] 5. Accord courant en grand (réutiliser le nommage de deduced_chord_name).
- [ ] 6. Option afficher/masquer.
- [ ] 7. Vérification utilisateur (STOP) — accords visibles et plausibles sur 2 morceaux.
