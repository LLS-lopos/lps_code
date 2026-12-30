# Plan d'amélioration Lopos

## Constat (2026-12-29)
- Pipeline fonctionnel : lexer, parseur, AST, analyse sémantique, imports, générateurs C et ASM.
- Backend ASM x86-64 disponible pour Linux, macOS et Windows, avec cible explicite via `--cible`.
- `cargo test` est vert avec 71 tests ; 17 exemples sont vérifiés en parité C/ASM.
- Le dépôt contient un commit de stabilisation : `e7ddd3c`.
- Prochaine priorité : valider les exemples et le backend ASM sur de vraies machines macOS/Windows, puis sécuriser les contrôles sémantiques avant la version 0.2.0.

## Priorités

## Roadmap complète — faire de Lopos un langage généraliste

Cette roadmap vise à transformer Lopos, actuellement adapté aux algorithmes et
aux programmes console, en langage utilisable pour des applications réelles.
L'objectif est de couvrir les principaux domaines de programmation sans
promettre que toutes les bibliothèques spécialisées seront réimplémentées dans
le compilateur lui-même.

### Phase 0 — Stabiliser le socle actuel

- [x] Lexer, parseur, AST et analyse sémantique communs aux backends.
- [x] Compilation C et ASM x86-64.
- [x] Fonctions, récursivité, classes, méthodes et imports.
- [x] Tableaux, listes, dictionnaires et entrées/sorties console.
- [x] Diagnostics sémantiques avec ligne et colonne.
- [ ] Définir une spécification formelle de la syntaxe et des types.
- [x] Ajouter des tests de compatibilité pour les exemples de référence de la Phase 0.
- [ ] Séparer clairement les erreurs lexicales, syntaxiques, sémantiques et
      d'édition de liens.

**Critère de sortie :** aucun changement de backend ne doit modifier le
comportement défini par les tests différentiels C/ASM.

### Phase 1 — Types et mémoire robustes

- [x] Ajouter les types déclaratifs `option(type)` et
      `resultat(type_succes, type_erreur)` dans l'AST et le parseur.
- [x] Ajouter les constructeurs et les tests de présence des valeurs
      `option`/`resultat`.
- [x] Ajouter la lecture typée des entiers, décimaux et textes.
- [x] Ajouter la propagation explicite avec `propager(resultat)`.
- [ ] Ajouter une propagation automatique implicite des erreurs
      `option`/`resultat`.
- [ ] Compléter le système de types : types optionnels, unions ou variantes,
      conversions explicites et vérification des retours de fonction.
- [x] Vérifier les types des déclarations, affectations et champs de classes.
- [ ] Remplacer les chaînes de types internes (`"int"`, `"char*"`, etc.) par
      une représentation de types unique.
- [ ] Ajouter des génériques pour les listes, dictionnaires et fonctions.
- [ ] Définir la mutabilité et les règles de passage par valeur ou référence.
- [ ] Choisir une stratégie mémoire documentée :
      gestion automatique, comptage de références, ownership ou combinaison.
- [ ] Implémenter l'ARC pour les classes, textes, listes et dictionnaires sur
      les deux backends.
- [x] Choisir les références faibles `faible(Type)` pour casser les cycles
      d'objets.
- [x] Ajouter un compteur de références aux handles `option/resultat` dans les
      runtimes C et ASM.
- [x] Gérer automatiquement `retain/release` pour les variables locales
      explicitement typées `option`/`resultat`, y compris les affectations.
- [x] Gérer automatiquement `retain/release` pour les paramètres et les
      retours de fonctions `option`/`resultat` sur les deux backends.
- [ ] Ajouter les destructeurs ou mécanismes de libération nécessaires.
- [ ] Détecter les accès hors limites et les utilisations de valeurs invalides.

**Critère de sortie :** les programmes courants ne provoquent pas de fuite ou
de corruption mémoire silencieuse dans les bibliothèques standard.

### Phase 2 — Bibliothèque standard de base

- [ ] Module `texte` : recherche, découpage, remplacement, encodage UTF-8.
- [ ] Module `math` : constantes, fonctions usuelles et nombres aléatoires.
- [ ] Module `temps` : dates, durées, horodatage et temporisateurs.
- [ ] Module `chemins` : manipulation portable des chemins de fichiers.
- [ ] Module `collections` : pile, file, ensemble, map et itérateurs.
- [ ] Module `resultat`/`option` pour gérer explicitement les erreurs et valeurs
      absentes.
- [ ] Formatage de chaînes avec interpolation sûre.
- [ ] Documentation et tests de chaque module sur Linux, macOS et Windows.

**Critère de sortie :** les petits outils console ne nécessitent plus de code
C ou de fonctions runtime spécifiques.

### Phase 3 — Fichiers, processus et système

- [ ] Lire et écrire des fichiers texte et binaires.
- [ ] Créer, supprimer, copier et parcourir des fichiers et répertoires.
- [ ] Lire les variables d'environnement.
- [ ] Obtenir les arguments et le répertoire courant.
- [ ] Lancer des processus externes et récupérer leur sortie et leur code retour.
- [ ] Gérer les flux standard, les pipes et la redirection.
- [ ] Ajouter une API portable pour les permissions et métadonnées de fichiers.
- [ ] Garantir la fermeture des ressources en cas d'erreur.

**Critère de sortie :** Lopos peut produire des outils comme `grep`, un
générateur de fichiers, un convertisseur de données ou un script d'automatisation
portable.

### Phase 4 — Erreurs, tests et débogage

- [ ] Introduire une syntaxe standard pour retourner ou propager les erreurs.
- [ ] Ajouter les traces d'appels et les messages d'erreur enrichis.
- [ ] Ajouter un mode debug avec assertions et vérifications runtime.
- [ ] Fournir un framework de tests Lopos (`test`, assertions, fixtures).
- [ ] Fournir des outils de benchmark et de profilage simples.
- [ ] Préserver les positions source jusqu'au code généré et aux traces runtime.
- [ ] Ajouter des tests de non-régression pour chaque bug corrigé.

**Critère de sortie :** un projet Lopos peut être testé et diagnostiqué sans
écrire de code de test dans un autre langage.

### Phase 5 — Interopérabilité et écosystème

- [ ] Concevoir une FFI C stable et documentée.
- [ ] Permettre l'utilisation de bibliothèques système et tierces.
- [ ] Définir une ABI Lopos versionnée pour les modules compilés.
- [ ] Créer un gestionnaire de paquets et un fichier de projet (`lopos.toml`).
- [ ] Ajouter un registre ou une source de dépendances vérifiable.
- [ ] Gérer les versions, les plateformes et les dépendances transitives.
- [ ] Ajouter la génération de bibliothèques statiques et dynamiques.
- [ ] Fournir un format de distribution reproductible.

**Critère de sortie :** un projet Lopos peut utiliser une bibliothèque externe
sans modifier le compilateur.

### Phase 6 — Réseau et données

- [ ] Ajouter TCP, UDP et résolution DNS.
- [ ] Ajouter HTTP/HTTPS via une bibliothèque portable.
- [ ] Ajouter JSON, CSV et formats binaires courants.
- [ ] Ajouter TLS sans implémentation cryptographique maison.
- [ ] Ajouter des timeouts, annulations et limites de taille.
- [ ] Ajouter une API client et serveur minimale.
- [ ] Documenter les modèles de sécurité et les erreurs réseau.

**Critère de sortie :** Lopos peut créer des clients HTTP, des services réseau
simples et des outils de traitement de données.

### Phase 7 — Concurrence et asynchronisme

- [ ] Définir les tâches, threads et primitives de synchronisation.
- [ ] Ajouter canaux, verrous, événements et pools de tâches.
- [ ] Ajouter une syntaxe `async`/`attendre` si elle est réellement nécessaire.
- [ ] Définir les règles de partage mémoire et de sécurité entre threads.
- [ ] Ajouter l'annulation et la propagation des erreurs asynchrones.
- [ ] Tester les comportements déterministes et les courses de données.

**Critère de sortie :** les programmes concurrents restent portables et
diagnosticables sur les trois systèmes supportés.

### Phase 8 — Interfaces graphiques et applications

- [ ] Définir une couche d'abstraction pour fenêtres, événements et entrées.
- [ ] Permettre l'intégration de bibliothèques GUI externes par FFI.
- [ ] Ajouter éventuellement une bibliothèque GUI officielle minimale.
- [ ] Ajouter le support audio, image et vidéo via bibliothèques externes.
- [ ] Fournir des exemples d'application desktop.
- [ ] Étudier séparément la compilation WebAssembly pour les applications web.

**Critère de sortie :** une application Lopos peut disposer d'une interface
graphique sans contourner le langage avec un programme principal externe.

### Phase 9 — Outils de développement

- [ ] Fournir un formatteur officiel.
- [ ] Fournir un analyseur statique et un linter.
- [ ] Fournir un serveur LSP pour les éditeurs.
- [ ] Ajouter autocomplétion, navigation, renommage et diagnostics en direct.
- [ ] Ajouter un débogueur ou une intégration avec `gdb`/`lldb`.
- [ ] Documenter une convention de projet et une structure de modules.
- [ ] Ajouter des modèles de projets (`console`, `bibliothèque`, `service`).

**Critère de sortie :** un développeur peut créer, modifier, tester et
distribuer un projet Lopos avec des outils officiels.

### Phase 10 — Portabilité et publication

- [ ] Maintenir Linux, macOS et Windows sur x86-64.
- [ ] Évaluer ARM64 Linux/macOS/Windows après stabilisation de l'ABI.
- [ ] Ajouter une CI complète pour les compilateurs, runtimes et bibliothèques.
- [ ] Publier des binaires officiels et des sommes de contrôle.
- [ ] Documenter les licences, la sécurité et la politique de compatibilité.
- [ ] Versionner le langage, la bibliothèque standard et l'ABI séparément.
- [ ] Publier une spécification de compatibilité pour chaque version majeure.

**Critère de sortie :** un projet Lopos peut être compilé et distribué de façon
reproductible sur les plateformes officiellement supportées.

### Ordre de priorité recommandé

1. Stabiliser le langage et le système de types.
2. Finaliser la gestion mémoire et les erreurs.
3. Construire la bibliothèque standard de base.
4. Ajouter les fichiers, processus et tests.
5. Ajouter la FFI et le gestionnaire de paquets.
6. Ajouter réseau et concurrence.
7. Ajouter GUI, WebAssembly et outils avancés.

La FFI et la bibliothèque standard doivent être conçues avant le réseau, la
GUI et les bases de données : ces fonctionnalités dépendent de bibliothèques
externes et ne doivent pas être codées directement dans le cœur du compilateur.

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
- [x] Compilation/exécution des programmes `.lps` de démonstration et des tests de dictionnaires.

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

## Priorités suivantes

### P13 — Validation du projet et des plateformes

- [x] Compiler les 17 exemples de `exemples/` avec le backend C.
- [x] Compiler les 17 exemples de `exemples/` avec le backend ASM Linux.
- [x] Comparer les sorties et les codes de retour C/ASM des exemples.
- [x] Ajouter un test différentiel automatisé dédié aux appels C/ASM et compiler tous les fichiers de `exemples/`.
- [ ] Tester l'exécution ASM sur une vraie machine macOS x86-64.
- [ ] Tester l'exécution ASM sur Windows x86-64 avec `kernel32`.
- [x] Ajouter une matrice CI Linux/macOS/Windows dans `.github/workflows/ci.yml`.
- [x] Documenter les prérequis exacts par plateforme (`gcc`, `clang`, `as`, `ld`, `lld-link`, MinGW).

### P14 — Contrôles sémantiques prioritaires

- [x] Vérifier l'arité des appels de fonctions et de méthodes dans l'analyse sémantique commune aux backends.
- [x] Vérifier les types des arguments, y compris les paramètres de classes et les listes.
- [x] Vérifier que le type déclaré d'une fonction correspond aux instructions `retour`.
- [x] Produire des erreurs avec ligne et colonne cohérentes pour les erreurs lexicales, syntaxiques et sémantiques.
- [x] Ajouter des tests de régression pour les appels invalides et les retours incompatibles.

### P15 — Compléter le backend ASM

- [x] Dépasser la limite de 6 arguments avec passage des arguments supplémentaires sur la pile selon l'ABI interne x86-64.
- [x] Exposer `argc`/`argv` dans `principal(argc: (entier), argv: (tableau(texte)))`.
- [x] Ajouter des tests de génération et d'exécution pour les appels longs et `argc`/`argv`.
- [x] Préserver l'alignement de pile et les registres nécessaires dans les appels ASM et les wrappers de runtime.

### P16 — Évolutions du langage

- [ ] Composition de classes.
- [ ] Chaînes dynamiques et gestion mémoire documentée.
- [ ] Types et génériques plus robustes.
- [ ] Évaluer le type `classeur` (DOD) après stabilisation du typage.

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
- [x] Lever la limite de 6 arguments en ASM (passage des arguments supplémentaires sur la pile selon l'ABI interne x86-64).
- [x] Vérification d'arité et de types des appels commune aux deux backends (dans `analyse_semantique`).
- [ ] Arguments par défaut / arguments nommés / fonctions variadiques.
- [x] Exposer `argc`/`argv` à `principal(argc, argv)`.

**Vérification**
- [x] `cargo build --release`, `cargo test` (71 tests), parité C/ASM sur tous les fichiers exécutables de `exemples/` (17 programmes) et sur les fichiers de test du dépôt.
- [x] Backend ASM x86-64 multi-plateforme : runtime Linux/macOS/Windows, option `--cible`, génération d'objets Mach-O/COFF en compilation croisée et Makefile `ASM_CIBLE`.

### P17 — Préparer la version 0.2.0

- [ ] Valider complètement P13 et P14 (les exécutions réelles macOS/Windows restent à faire).
- [x] Mettre à jour la version dans `Cargo.toml` vers `0.2.0` et vérifier `lopos --version`.
- [x] Ajouter `CHANGELOG.md` avec les changements depuis 0.1.x.
- [x] Documenter l'installation Linux, macOS, Windows et Git Bash dans `README.md`.
- [x] Vérifier la compilation release, les 71 tests et la création du paquet avec `cargo package --allow-dirty --no-verify`.
- [ ] Créer la release Git finale après validation P13/P14.
