# Plan — Quitter sans confirmation
Critère de fin : cliquer sur « Exit » du menu principal ferme l'application immédiatement, sans page ni popup de confirmation ; les autres boutons et raccourcis restent inchangés.

- [x] 1. state.rs : `go_back()` — supprimer l'ancien cas « dernière page → Page::Exit » (la pile ne descend jamais sous Main) + supprimer la variante `Page::Exit` de l'enum — `cargo check -p neothesia`
- [x] 2. menu_scene/mod.rs : bouton « Exit » (main_page_ui L251) → envoyer directement `NeothesiaEvent::Exit` — `cargo check -p neothesia`
- [x] 3. menu_scene/mod.rs : supprimer l'ancienne page de confirmation — fonction `exit_page_ui`, son match arm dans `draw`, et le branchement `Page::Exit` dans `window_event` (Enter/Escape) — `cargo check -p neothesia`
- [x] 4. locals.rs : supprimer `exit_question()` + `no()`/`yes()` devenus morts (plus aucun consommateur) — `cargo check -p neothesia`
- [x] 5. `taskkill //F //IM neothesia.exe` + `cargo build --release -p neothesia`
- [x] 6. Vérification utilisateur (STOP) — ouvrir le menu principal, cliquer « Exit » : l'app ferme d'un seul clic ; « Select file »/« Settings »/retour (bouton gauche, Échap) restent normaux. ✅ confirmé user.

## Hors périmètre
- Raccourci clavier dédié pour quitter (actuellement aucun sur la page Main).
- Confirmation à la fermeture de la fenêtre (croix) : déjà directe, inchangée.
