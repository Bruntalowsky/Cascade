# Problème
Fonctionnalité « Accords déduits par mesure » : ouvrir un MIDI sans accords (ex. `midi-file/Adele_Skyfall.mid`) et voir Am, F, C, G affichés sur les mesures du waterfall + l'accord courant en grand. Le code compile, les 34 tests unitaires passent, mais la validation utilisateur (étape 7) est en cours : l'utilisateur rapporte « ça a l'air de nonctionne[r] » (probablement « ça a l'air de fonctionner » ou « ça ne fonctionne pas » — à trancher à l'écoute/visuel). Le présent dossier demande une revue externe de la plausibilité de la détection (gabarits triades, score, lissage) et de l'affichage.

# Étape du plan
Étape 7. Vérification utilisateur (STOP) — accords visibles et plausibles sur 2 morceaux. Étape 7 seule non cochée dans `docs/PLAN.md`.

# Ce qui a été essayé
- Implémentation complète étapes 1-6 (détection `chords.rs`, champ `Song.chords`, affichage `draw_deduced_chords`, toggle config) → `cargo check -p neothesia` OK, `cargo test -p neothesia --bin neothesia` = 34 passed (dont 9 tests chords).
- Fix `.copied().flatten()` → `.cloned().flatten()` (E0277, `Option<String>` non Copy) + annotation `Vec<ChordSpan>` (E0282) → compile OK.
- `cargo build --release` + copie `Release/neothesia.exe` (12 812 800 o) → binaire livré pour essai utilisateur.
- Comparaison avec `scene/freeplay/mod.rs::chords::deduce_name` existant (triades + 7èmes + 6èmes + sus + 9èmes + power) → pas importé pour l'étape 1 (gabarits simples M/m seulement), à reconsidérer si la plausibilité est jugée faible.

# Hypothèses
- La détection triades seules (pas de 7èmes/6èmes/sus) peut produire des noms trop simples ou faux sur des progressions riches (Skyfall alterne beaucoup d'accords 7èmes).
- L'exclusion « canal 9 + pistes drums-only » + la règle basse = note la plus basse de la fenêtre peut mal identifier la basse si la piste basse est sur un canal séparé ou si des notes aiguës entrent dans la fenêtre.
- L'affichage `y_top` du label par span peut masquer/superposer les labels quand les mesures sont courtes (font 17 vs hauteur de mesure).
- L'accord courant en grand utilise `time_without_lead_in()` (f32, sans lead-in) : si les spans sont en temps absolu du MIDI, c'est cohérent ; sinon décalage constant.
- Le rapport utilisateur ambigu (« nonctionne ») peut être un bug réel non reproduit (rien de visible, ou noms inplausibles) — aucune sortie écran/log fournie.

# Question précise
La déduction (gabarits, score, lissage) et l'affichage (position des labels, détection de l'accord courant) sont-ils corrects et plausibles sur un morceau réaliste comme Adele_Skyfall.mid, et faut-il enrichir le nommage (7èmes/6èmes) et la sélection de la basse ?
