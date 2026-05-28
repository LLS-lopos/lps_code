# AGENTS.md - Compilateur Lopos

## Commandes rapides

```bash
cargo build --release          # Compiler le compilateur
lopos -c fichier.lps         # Compiler en executable
lopos -e fichier.lps        # Compiler et executer
cargo test                   # Lancer les tests (20+)
```

## Structure du projet

- `src/main.rs` - Point d'entrée CLI
- `src/analyseur_lexical/` - Analyseur lexical (tokens)
- `src/analyseur_syntaxique/` - Parseur
- `src/arbre_syntaxique/` - Définitions AST
- `src/generateur_c/` - Générateur de code C (logique principale)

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

## Workflow de test

1. Compiler : `cargo build --release`
2. Compiler le fichier : `lopos -c demo.lps`
3. Exécuter : `./demo` ou `echo "entree" | ./demo`
4. Vérifier : `cargo test`

## Fichiers à tester après modifications

- `demo.lps` - fonctionnalités complètes (classes, fibonacci, premiers, saisie)
- `test_rpg_classe.lps` - logique de jeu RPG
- `t1.lps` - appels de fonctions

## Fonctions clés du générateur

- `inferer_type()` - inférer le type d'une expression
- `generer_expression()` - générer une expression C
- `generer_instruction()` - générer une instruction C
- Types : `type_vers_c()`, `est_type_primitif()`

## Docs de référence

- `CONTEXTE.md` - contexte technique
- `README.md` - guide d'utilisation