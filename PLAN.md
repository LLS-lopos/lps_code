# Plan d'amélioration Lopos

## Constat (2026-05-28)
- Pipeline fonctionnel (lexer/parser/AST/générateur C), `cargo test` OK (21 tests au départ, 33 après P3).
- Gros WIP non commité: imports de modules, dictionnaires, `--init`/`--version`, mises à jour docs.
- Artefacts générés présents dans l'arbre de travail (`*.c`, binaires de démo/tests) et `.gitignore` trop large (`/**.*c`, `/**.*lps`) qui masque des sources.
- Décision produit : conserver le générateur C **et** ajouter un backend ASM x86-64, sélectionnables via `--compile-c` / `--compile-asm` (`--compile-c` par défaut). La roadmap produit non traitée reste en dernier.

## Priorités

### P1 — Stabiliser le WIP (fait en premier)
- [x] Corriger `.gitignore` pour ignorer seulement les artefacts générés, pas les sources `.lps`.
- [x] Sortir les binaires/C générés du suivi Git quand ce sont des sorties de build.
- [x] Vérifier compilation/tests après nettoyage.

### P2 — Dette technique immédiate
- [x] Supprimer le code mort / warnings (`DiviseEntiereEgal`, fonctions inutilisées, duplications).
- [x] Clarifier les erreurs runtime/compilation (message "Appel non supporte" avec contexte).
- [x] Garder le comportement existant stable (pas de refactor large).

### P3 — Fiabilité des nouveautés
- [x] Ajouter tests parser/générateur pour imports (`import`, `dans ... import`, symbole manquant).
- [x] Ajouter tests dictionnaires (`cle()`, `valeur()`, littéral, affectation).
- [x] Ajouter tests listes typées / `pour ... dans`.
- [x] Ajouter test CLI smoke pour `--init` (création dossier/fichiers).

### P4 — Aligner spec et implémentation
- [x] Documenter limites actuelles (résolution imports, collisions symboles, typage dictionnaires, messages d'erreur).
- [x] Mettre à jour README/CONTEXTE/DOCS avec les comportements réellement supportés.

### Vérification P1–P4
- [x] `cargo build --release` sans warning, `cargo test` (33 tests).
- [x] Compilation/execution des exemples `.lps` (demo, t1, RPG, dictionnaires).

### P5 — Double backend C + ASM (à traiter maintenant, sans supprimer le C)

**CLI (sous-commandes dédiées, `--compile-c` par défaut)**
- `lopos --compile-c f.lps` : compile via C (identique à `-c`, défaut).
- `lopos --compile-asm f.lps` : compile via ASM.
- `lopos -c f.lps` : alias de `--compile-c`.
- `lopos -e f.lps` : compile + exécute en C.
- `lopos --compile-asm -e f.lps` (ou `-e --compile-asm f.lps`) : compile + exécute en ASM.
- `--aide`, `--version`, `--init` inchangés ; le Makefile de `--init` reste sur `-c` (C par défaut).
- Parser les arguments en `Commande { Backend::{C, Asm}, executer, fichier }` au lieu du `match args[1]` (`src/main.rs:24`) ; rejeter `--compile-c --compile-asm` ensemble et les fichiers manquants.
- `compiler(fichier, backend, executer)` conserve le frontend commun (lexer → parser → `resoudre_imports`, `src/main.rs:67-90`) et ne dispache que génération + assemblage : `.c` + `gcc` vs `.s` + `as`/`ld` ; exécution de `./<nom>` identique.

**Architecture**
- [ ] M0 — Extraire `construire_env`, `collecter_types_inst` et l'inférence de types (`src/generateur_c/mod.rs:381-462`, `:1262-1475`) vers `src/analyse_semantique/` ; définir le trait `Generateur { fn generer(&mut self, &Programme) -> Result<String, String> }` implémenté par `GenerateurC` et `GenerateurAsm`, afin que `src/main.rs` ne dépende plus d'un backend concret.
- [ ] M1 — Créer `src/generateur_asm/` (`_start` → `principal` → syscall `exit`), brancher `as` + `ld` et les sous-commandes ; vérifier que `--compile-c` reste inchangé.
- [ ] M2 — IR 3-adresses → prologue/epilogue SysV AMD64 (`rdi..r9`, `rax`, pile alignée 16), slots de 8 octets ; `entier`/`booleen` → i64, `decimal` → f64 (SSE), `texte`/listes/dicos/classes → pointeurs ; layout des classes par offsets, primitifs par valeur, classes par pointeur.
- [ ] M3 — Runtime sans libc : `mmap`/`brk`, `write`/`read`, `strlen`/`strcmp`/`memcpy`, formatage i64/f64, `affiche`, `saisie`/`saisie_nombre`, concaténation dynamique (remplace `char _tmp[256]` + `sprintf`), port des `liste_*` et `dict_*` typés.
- [ ] M4 — Parité AST : `Si/Sinon/Alors`, `TantQue`, `PourRange`, `PourIn`, `Quitter`, `Retour`, `AccesChamp`/`AccesTableau`, `Nouveau`, appels de fonctions/méthodes, `Dictionnaire`, `Liste`, opérateurs composés.

**Tests & documentation**
- [ ] Tests de parsing CLI (formes ci-dessus, défaut, conflits, fichiers manquants).
- [ ] Tests unitaires `GenerateurAsm` + tests différentiels `--compile-c` vs `--compile-asm` sur `demo.lps`, `t1.lps`, `test_rpg_classe.lps`, `test_dict*.lps` (stdout + code de retour).
- [ ] `cargo build --release` sans warning, `cargo test` vert, `.gitignore` étendu à `*.s`, mise à jour de `README.md`, `CONTEXTE.md`, `AGENTS.md`.

**Compromis / décisions**
- Nom de l'exécutable : `<nom>` pour les deux backends (dernier compilé gagne, compatible avec `--init`) ; un suffixe `_asm` reste possible si l'écrasement pose problème.
- Périmètre ASM : Linux x86-64 avec `as`/`ld` (binutils), sans libc → pas de FFI externe ; une écriture ELF directe en Rust supprimerait binutils mais alourdirait le projet.

### P6 — Roadmap produit non traitée (à traiter en dernier)
Conservée intégralement ; les deux items ASM sont couverts par P5 et seront clos une fois P5 terminé.
- [ ] Composition de classes.
- [ ] Meilleure gestion des erreurs (ligne/colonne cohérentes partout).
- [ ] Chaînes dynamiques (heap).
- [ ] Types/génériques plus robustes.
- [ ] Type `classeur` (DOD).
- [ ] Backend ASM / option `-asm` (couvert par P5).
- [ ] Choix du code généré `lopos -c -asm fichier.lps` (couvert par P5).
