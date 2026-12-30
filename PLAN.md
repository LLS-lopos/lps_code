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

### P5 — Double backend C + ASM (terminal, sans supprimer le C)

**CLI (sous-commandes dédiées, `--compile-c` par défaut)**
- `lopos --compile-c f.lps` : compile via C (identique à `--cc` / `-c`, défaut).
- `lopos --compile-asm f.lps` : compile via ASM (identique à `--casm`).
- `lopos -c f.lps` : alias de `--compile-c`.
- `lopos -e f.lps` : compile + exécute en C.
- `lopos --compile-asm -e f.lps` (ou `-e --compile-asm f.lps`) : compile + exécute en ASM.
- `--aide`, `--version`, `--init` inchangés ; le Makefile de `--init` reste sur `-c` (C par défaut).
- Parser les arguments en `Commande { Backend::{C, Asm}, executer, fichier }` au lieu du `match args[1]` (`src/main.rs:24`) ; rejeter `--compile-c --compile-asm` ensemble et les fichiers manquants.
- `compiler(fichier, backend, executer)` conserve le frontend commun (lexer → parser → `resoudre_imports`) et ne dispache que génération + assemblage : `.c` + `gcc` vs `.s` + outils de la plateforme ; exécution de `./<nom>` identique.

**Architecture**
- [x] M0 — Extraire `construire_env`, `collecter_types_inst` et l'inférence de types (`src/generateur_c/mod.rs:381-462`, `:1262-1475`) vers `src/analyse_semantique/` ; définir le trait `Generateur { fn generer(&mut self, &Programme) -> Result<String, String> }` implémenté par `GenerateurC` et `GenerateurAsm`, afin que `src/main.rs` ne dépende plus d'un backend concret.
- [x] M1 — Créer `src/generateur_asm/`, brancher l'assemblage/édition de liens par plateforme et les sous-commandes ; vérifier que `--compile-c` reste inchangé.
- [x] M2 — IR 3-adresses → prologue/epilogue SysV AMD64 (`rdi..r9`, `rax`, pile alignée 16), slots de 8 octets ; `entier`/`booleen` → i64, `decimal` → f64 (SSE), `texte`/listes/dicos/classes → pointeurs ; layout des classes par offsets, primitifs par valeur, classes par pointeur.
- [x] M3 — Runtime natif : allocation statique sur `.bss`, entrée/sortie plateforme, `strlen`/`strcmp`/`memcpy`, formatage i64/f64, `affiche`, `saisie`/`saisie_nombre`, concaténation dynamique (remplace `char _tmp[256]` + `sprintf`), port des `liste_*` et `dict_*` typés.
- [x] M4 — Parité AST : `Si/Sinon/Alors`, `TantQue`, `PourRange`, `PourIn`, `Quitter`, `Retour`, `AccesChamp`/`AccesTableau`, `Nouveau`, appels de fonctions/méthodes, `Dictionnaire`, `Liste`, opérateurs composés.

**Tests & documentation**
- [x] Tests de parsing CLI (formes ci-dessus, défaut, conflits, fichiers manquants).
- [x] Tests unitaires `GenerateurAsm` + tests différentiels `--compile-c` vs `--compile-asm` sur `demo.lps`, `t1.lps`, `test_rpg_classe.lps`, `test_dict*.lps` (stdout + code de retour).
- [x] `cargo build --release` sans warning, `cargo test` vert (44), `.gitignore` étendu à `*.s`, mise à jour de `README.md`, `CONTEXTE.md`, `AGENTS.md`.

**Compromis / décisions**
- Nom de l'exécutable : `<nom>` pour les deux backends (dernier compilé gagne, compatible avec `--init`) ; un suffixe `_asm` reste possible si l'écrasement pose problème.
- Périmètre ASM : x86-64 Linux/macOS/Windows, avec runtime natif (syscalls Linux, libSystem macOS, kernel32 Windows) et sans FFI Lopos externe. En compilation croisée, un objet Mach-O/COFF est généré puis lié sur la plateforme cible.

### P6 — Nouvelle syntaxe d'imports (fait)
Les deux items ASM sont clos via P5.
- [x] Nouvelle syntaxe d'imports avec le mot-clé `importer` :
  - `dans "mon fichier" importer _all` — importe tous les symboles (classes et fonctions) du module.
  - `dans "mon fichier" importer "ma_fonction_1, ma_fonction_2"` — importe uniquement les symboles listés (chaîne entre guillemets, séparés par des virgules).
  - Le chemin `"mon fichier"` est résolu relativement au fichier courant (extension `.lps` implicite, chemins relatifs `../` et sous-dossiers supportés) ; cycles tolérés, erreur si un symbole demandé est introuvable.
  - Articulé avec la syntaxe actuelle `import (module)` / `dans (module) import (sym1, sym2)` : lexer (`Dans`, `Importer`, `Tout`), parseur (AST `Import`), `resoudre_imports` avec cache canonique et déduplication, tests lexer/parseur/résolution/compilation C+ASM, doc mise à jour.
- [x] Vérification P6 : `cargo build --release`, `cargo test` vert, parité C/ASM sur imports avec espaces, sous-dossiers et symboles sélectifs.

### P7
- [ ] Composition de classes.
### P8
- [ ] Meilleure gestion des erreurs (ligne/colonne cohérentes partout).
### P9
- [ ] Chaînes dynamiques (heap).
### P10
- [ ] Types/génériques plus robustes.
### P11
- [ ] Type `classeur` (DOD).
- [x] Backend ASM / option `-asm` (couvert par P5).
- [x] Choix du code généré `lopos -c -asm fichier.lps` (couvert par P5).

### P12 — Arguments de fonction : consolidation et extensions

**État actuel (déjà implémenté)**
- [x] Déclaration `fonc nom(p: (type), ...) -> (type):` (`parser_fonction`, AST `Fonction.parametres`) et `fonc methode(p: (type), ...)` pour les classes.
- [x] Appels `nom(arg1, arg2, ...)` (`Expression::Appel { arguments }`), passage par valeur pour les primitifs et par pointeur pour les classes, récursion et appels imbriqués.
- [x] Génération C (`generateur_c/mod.rs`) et ASM (`generateur_asm/mod.rs`, SysV `rdi..r9`), vérification de l'arité côté ASM.
- [x] Exemples dédiés et vérifiés en parité C/ASM : `exemples/05_fonctions_sans_arguments.lps`, `exemples/06_fonctions_arguments.lps`, `exemples/07_classes_et_methodes.lps` + index dans `exemples/README.md`.

**Corrections relevées lors de la création des exemples (appliquées)**
- [x] Paramètres `(texte)` : `generateur_c` retirait `*` avant `est_type_primitif` → générait `char` au lieu de `char*` (prototypes, définitions et suivi des types). Émettre `type_c` tel quel pour les primitifs.
- [x] Backend ASM : promotion implicite `int` → `double` (`cvtsi2sd`) dans les opérations mixtes ; `inferer_type` / `inferer_type_cible` étendus à `Soustraction`, `Multiplication`, `Division`, `Modulo` ; `RetourLigne`/`Tabulation` et `soi.champ` typés ; indexage `l[i]` et `pour ... dans` sur listes typées (`int`, `double`, `char*`) alignés avec le C ; `supprime()` spécialisé par taille d'élément côté C.
- [x] Lexer : `lire_indentation` avance par `c.len_utf8()` dans les commentaires `#` (UTF-8 accepté) ; mot-clé `non` ajouté (`TypeJeton::Non`), documenté dans le README.
- [x] Parseur : `%=` (`TypeJeton::ModuloEgal`) ajouté ; `retour()` / `tab()` reconnus comme expressions `RetourLigne` / `Tabulation`.
- [x] `EnvironnementTypes` : `construire_env` vide les locaux avant chaque fonction/méthode ; `generateur_c` sauvegarde/restaure `types_vars`, `types_params`, `types_listes`, `types_dicts` autour de chaque fonction (plus de collision `->` / `.`).

**Extensions possibles (après corrections)**
- [ ] Lever la limite de 6 arguments en ASM (passage des arguments supplémentaires sur la pile selon SysV AMD64).
- [ ] Vérification d'arité et de types des appels commune aux deux backends (dans `analyse_semantique`).
- [ ] Arguments par défaut / arguments nommés / fonctions variadiques.
- [ ] Exposer `argc`/`argv` à `principal()`.

**Vérification**
- [x] `cargo build --release`, `cargo test` (59 tests), parité C/ASM sur tous les fichiers exécutables de `exemples/` (17 programmes) et sur les fichiers de test du dépôt.
- [x] Backend ASM x86-64 multi-plateforme : runtime Linux/macOS/Windows, option `--cible`, génération d'objets Mach-O/COFF en compilation croisée et Makefile `ASM_CIBLE`.
