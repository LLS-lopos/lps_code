# AGENTS.md - Compilateur Lopos

## Commandes rapides

```bash
cargo build --release                 # Compiler le compilateur
lopos --compile-c fichier.lps         # Compiler via C (defaut, alias --cc / -c)
lopos --compile-asm fichier.lps       # Compiler via ASM x86-64 (alias --casm)
lopos -e fichier.lps                  # Compiler (C) et executer
lopos --compile-asm -e fichier.lps    # Compiler (ASM) et executer
cargo test                            # Lancer les tests (44)
```

## Structure du projet

- `src/main.rs` - Point d'entrée CLI (frontend commun + dispatch backend)
- `src/analyseur_lexical/` - Analyseur lexical (tokens)
- `src/analyseur_syntaxique/` - Parseur
- `src/analyse_semantique/` - Inférence de types partagée (`EnvironnementTypes`)
- `src/arbre_syntaxique/` - Définitions AST
- `src/generateur/` - Trait `Generateur`
- `src/generateur_c/` - Backend C
- `src/generateur_asm/` - Backend ASM x86-64 multi-plateforme + runtime natif

## Gotchas critiques

**Gestion des types dans le générateur C :**
- Les types primitifs (int, double, char*) sont passés PAR VALEUR dans les paramètres de fonctions
- Les types classes (personnalisés) sont passés comme POINTEURS (`Type*`)
- Utiliser `est_type_primitif()` dans `generateur_c/mod.rs` pour vérifier
- Sans cela, le C généré ne compile pas (manque `&` ou mauvais types pointeurs)

**Suivi des types de variables :**
- Toujours ajouter les vars à `self.types_vars` après déclaration avec le bon type
- Utiliser `.replace("*", "")` pour avoir le type sans suffixe pointeur
- Sans cela, les appels de méthodes et `affiche` génèrent du mauvais code

**Spécificateur de format pour affiche :**
- Par défaut utiliser `%s` pour les types inconnus (pas `%d`)
- Sinon génère un mauvais format printf

**Saisie :**
- Ajouter les vars à `self.types_vars` après génération
- `saisie_nombre` utilise maintenant `double` par défaut avec `%lf`
- Spécifier le type explicitement : `var x: (entier) = saisie_nombre("prompt")` pour utiliser `%d`

**Listes dynamiques :**
- `liste()` crée une liste vide (type `void*`), `taille(liste)`, `ajoute(liste, val)`, `supprime(liste, idx)` en C
- Les fonctions spécialisées sont générées selon le type des valeurs :
  - `liste_ajoute_int()` / `liste_get_int()` pour les entiers
  - `liste_ajoute_double()` / `liste_get_double()` pour les décimaux
  - `liste_ajoute_char_ptr()` / `liste_get_char_ptr()` pour les textes
- Le type est tracké via `self.types_listes` HashMap dans le générateur
- Les boucles `pour elem dans liste` utilisent le bon getter selon le type

**Formatage printf :**
- Le générateur C utilise `%{0}sSLN` puis remplace `SLN` par `\n` pour éviter les problèmes d'échappement
- Ne pas utiliser `%s` directement dans `format!` - Rust l'interprète comme un placeholder
- Toujours utiliser cette astuce de remplacement pour générer le format printf correct

**Backend ASM (`src/generateur_asm/`) :**
- `GenerateurAsm` implémente `Generateur` ; `main.rs` instancie `GenerateurC` ou `GenerateurAsm` via `Box<dyn Generateur>`.
- `_start` → `principal` → syscall `exit` ; `r12` est la pile d'évaluation (8 Mo en `.bss`), `rbp` les slots locaux de 8 octets ; frame alignée sur 16.
- SysV AMD64 : six premiers arguments dans (`rdi..r9`), arguments supplémentaires sur la pile, `rax` résultat, f64 via `xmm0`/`xmm1` (bits dans un slot de 8 octets) ; classes par pointeur avec offsets de 8 octets.
- Runtime natif (`runtime.rs`) : `rt_alloc`, `rt_write`, `rt_read_line` (ligne par ligne), `rt_strlen`/`rt_strcmp`/`rt_strcpy`/`rt_strdup`, `rt_print_i64`/`rt_print_f64`/`rt_print_cstr`, `rt_parse_i64`/`rt_parse_f64`, `rt_concat_ss`, `rt_liste_*`, `rt_dict_*`; syscalls Linux, `libSystem` macOS et `kernel32` Windows.
- `liste()` et `[a, b]` utilisent la structure dynamique `{taille, capacite, donnees*}` ; `types_listes` suit le type des éléments pour `pour ... dans` et `affiche`.
- Limites : ASM x86-64 Linux/macOS/Windows, pas de FFI, pas de modulo sur `decimal` ; `affiche()` sur une liste ou `d.valeur()` affiche les octets bruts du pointeur (parité non garantie entre backends). Les arguments supplémentaires sont passés sur la pile.
- `--cible linux|macos|windows` sélectionne la plateforme ASM ; par défaut la plateforme hôte est utilisée. En compilation croisée, l'assembleur produit un objet (`.o`) et l'édition de liens finale est faite sur la plateforme cible.
- Sous Windows, l'édition de liens utilise Clang puis bascule sur GCC/MinGW pour les installations qui ne fournissent pas `kernel32.lib`.
- Promotions `int` → `double` (`cvtsi2sd`) dans les opérations mixtes côté ASM ; `types_listes` est synchronisé avec `env.types_listes` pour l'indexage `l[i]` et `pour ... dans`.
- Pour la parité C/ASM, `main` côté C retourne `0` explicitement et `Saisie` enregistre le type réel de la variable (`int`/`double`/`char*`).

**Imports (`src/main.rs`, `src/analyseur_syntaxique/`) :**
- Syntaxes supportées : `import (module)`, `dans (module) import (sym1, sym2)`, `dans "mon fichier" importer _all`, `dans "mon fichier" importer "sym1, sym2"`.
- `resoudre_imports` met en cache les modules par chemin canonique (cycles tolérés) et déduplique les symboles par nom ; `.lps` est ajouté si absent, le chemin est relatif au fichier déclarant.

## Workflow de test

1. Compiler : `cargo build --release`
2. Compiler le fichier : `lopos -c demo.lps`
3. Exécuter : `./demo` ou `echo "entree" | ./demo`
4. Vérifier : `cargo test`

## Fichiers à tester après modifications

- `demo.lps` - fonctionnalités complètes (classes, fibonacci, premiers, saisie)
- `test_rpg_classe.lps` - logique de jeu RPG
- `t1.lps` - appels de fonctions
- `test_dict*.lps` - dictionnaires et `valeur()`
- Differential C/ASM : `cargo test` (`test_differentiel_c_asm_*`)

## Fonctions clés du générateur

- `inferer_type()` - inférer le type d'une expression
- `generer_expression()` - générer une expression C
- `generer_instruction()` - générer une instruction C
- Types : `type_vers_c()`, `est_type_primitif()`

## Docs de référence

- `CONTEXTE.md` - contexte technique
- `README.md` - guide d'utilisation
