# Plan — Navigation drag en mode play

Critère de fin : en mode lecture, glisser verticalement (clic gauche maintenu) dans la zone au-dessus du clavier fait avancer (bas) ou reculer (haut) la lecture ; un clic simple sans mouvement ne fait rien ; le jeu MIDI au clavier reste inchangé.

- [x] 1. playing_scene/mod.rs : champ `nav_last_y: Option<f32>` (init `None`) + reset à la fermeture du mode mains ; zone neutre play = `y > 75` (hors top bar) et `y < keyboard.pos().y` (au-dessus du clavier, zone déjà inerte — vérifié `handle_mouse_to_midi_event` n'agit que dans le bbox du clavier). Vérif : `cargo check -p neothesia`
- [x] 2. playing_scene/mod.rs (window_event, chemin play, hors bloc mode mains) : LMB press en zone neutre → `nav_last_y = Some(y)` ; `cursor_moved` pendant le drag → `vertical_scrub` (fonction existante, réutilisée telle quelle) + update `nav_last_y` ; LMB release ou sortie de la zone neutre → `nav_last_y = None` ; clic simple (sans mouvement) = neutre. Vérif : `cargo check -p neothesia`
- [ ] 3. Vérification utilisateur (STOP) — en mode lecture : drag bas = avancer, drag haut = reculer, clic simple au-dessus du clavier = rien, jeu au clavier par clic gauche = inchangé.

Hypothèse : la navigation ne s'active qu'au-dessus du clavier (zone déjà inerte), pour ne pas entrer en conflit avec le jeu MIDI au clavier.

## Hors périmètre
- Navigation au-dessus des touches (conflit avec le jeu MIDI).
- Double-clic / validation (spécifique au mode mains).
