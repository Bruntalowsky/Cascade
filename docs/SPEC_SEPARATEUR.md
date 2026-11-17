# SPEC — Séparateur dynamique de mains (style Synthesia « Fractionner ici »)

## 1. Concept
Un SPLIT = (instant de début, hauteur de coupure).
- Il s'applique à toutes les notes dont le DÉBUT est >= son instant,
  jusqu'au split suivant (exclu). Le dernier split vaut jusqu'à la fin du morceau.
- Pour une note sous l'effet d'un split : pitch < coupure → Left ; pitch >= coupure → Right.
- Avant le premier split : règle actuelle par piste (TrackConfig.hand).

## 2. Priorité (une seule règle, partout)
main effective d'une note =
  1. override manuel (hand_overrides[idx]) s'il existe ;
  2. sinon split actif à note.start s'il existe ;
  3. sinon TrackConfig.hand de sa piste.

Cette règle doit exister à UN SEUL endroit (song.rs). Le rendu du waterfall, le clavier,
le survol, le flip au clic et save_hands l'utilisent tous. Interdit de la recalculer ailleurs.

## 3. Modèle de données (neothesia/src/song.rs)
- Nouveau type : `HandSplit { start: Duration, pitch: u8 }` (Debug, Clone, Copy, PartialEq).
- `SongConfig.hand_splits: Vec<HandSplit>`, TOUJOURS trié par start, sans doublon de start.
- Le champ existant `hand_separator: u8` (60) sert de coupure par défaut d'un nouveau split.
- Fonctions pures :
  - `fn split_hand(&self, start: Duration, pitch: u8) -> Option<Hand>` :
    split = dernier dont split.start <= start (partition_point) ; aucun → None.
  - `fn effective_hand(&self, idx: usize, note: &MidiNote) -> Hand` : règle du §2.
  - `fn effective_hands(&self, notes) -> Vec<Hand>` : une main par index de NoteList.
  - `fn add_split(&mut self, start: Duration)` : coupure = celle du split actif à `start`,
    sinon hand_separator. Si un split existe déjà à ce start : ne rien créer.
  - `fn set_split_pitch(&mut self, start: Duration, pitch: u8)`
  - `fn remove_split_at(&mut self, start: Duration)`

## 4. Rendu
- Le waterfall reçoit directement `&[Hand]` (résultat de effective_hands), indexé comme
  NoteList, au lieu de (hand_map + overrides). Il ne décide plus rien lui-même.
- Recalculer effective_hands à chaque modification (flip, ajout/déplacement/suppression
  de split) puis appeler apply_hands_separator.
- En mode mains, pour chaque split, dessiner (quad_renderer_bg, à chaque frame) :
  - zone de l'instant du split jusqu'au split suivant (ou haut de l'écran) ;
  - à gauche de la coupure : bleu translucide (couleur Left, alpha ~0.25) ;
  - à droite : vert/violet translucide (couleur Right, alpha ~0.25) ;
  - une ligne verticale de 2 px sur la coupure (= key.x() de la touche `pitch`).
  - Conversion temps → y : même formule que hands_mode_note_rect (une fonction partagée,
    pas de copie de la formule).

## 5. Interactions (mode mains actif uniquement)
- Bouton « Fractionner ici » dans la top bar (+ touche S) : add_split(temps de lecture actuel).
- Glisser la ligne de coupure (clic G maintenu à ±6 px de la ligne) : la coupure suit
  le curseur, arrondie à la touche sous le curseur (KeyboardLayout).
- Clic D sur la ligne de coupure : supprime ce split.
- Clic G sur une note (hors ligne) : flip manuel comme aujourd'hui (override).
- Continuer : valide (= sortie du mode → save_hands, comportement actuel).
- Annuler : restaure hand_splits ET hand_overrides tels qu'à l'entrée dans le mode
  (copie faite à l'ouverture), puis sortie SANS sauvegarde.

## 6. Sauvegarde
- save_hands utilise effective_hand (§2) : les splits sont donc "cuits" dans le MIDI
  (notes déplacées vers la piste droite/gauche). Pas de fichier annexe en v1.
- Après rechargement, hand_splits et hand_overrides sont vides (le résultat est dans les pistes).

## 7. Cas limites
- Note qui commence exactement à l'instant d'un split : appartient à CE split.
- Note longue qui chevauche un split suivant : seul son début compte.
- Accord à cheval sur la coupure : chaque note est traitée séparément.
- Percussions (channel 9) : jamais concernées.
- Split à l'instant 0 : autorisé (remplace la règle par piste sur tout le morceau).

## 8. Tests (#[cfg(test)] dans song.rs, sans GPU)
- aucun split → effective_hand = main de la piste ;
- split (2 s, 60) : note à 1 s → piste ; note à 2 s pitch 59 → Left ; pitch 60 → Right ;
- deux splits (2 s, 60) et (5 s, 48) : note à 6 s pitch 50 → Right ;
- override prioritaire sur split ;
- add_split au même instant → pas de doublon ; liste toujours triée ;
- Annuler restaure exactement l'état initial.

## 9. Hors périmètre (v1)
Étiquettes G/D sur les notes, séparation automatique intelligente, splits persistés à part.

### Clavier
- Clé d'identité : `NoteKey = (track_id: usize, channel: u8, key: u8, start: Duration)`.
- song.rs : `fn hand_lookup(&self, notes) -> HashMap<NoteKey, Hand>` construit depuis effective_hands
  (si deux notes ont la même clé, la première gagne).
- Keyboard : `set_hand_lookup(HashMap<NoteKey, Hand>)`, appelé par apply_hands_separator.
- file_midi_events : sur note_on, couleur = lookup[(track_id, channel, key, instant de l'événement)],
  sinon couleur de la piste (comportement actuel).
- Le clavier ne contient AUCUNE règle de main (ni split, ni override).
- Diagnostic : compter les note_on non trouvés et le loguer une fois par seconde (`[hands] lookup miss: N`).