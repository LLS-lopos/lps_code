# Lopos — Guide d'utilisation

## Présentation

Lopos est un langage de programmation orienté objet compilé vers le langage C. Il offre une syntaxe claire en français avec des blocs définis par l'indentation (style Python).

## Structure du projet

```
Lopos/lps_code/
├── Cargo.toml
├── demo.lps                           # Exemple complet
├── README.md                          # Ce fichier
├── DEMO.md                            # Tous les exemples de code
├── CONTEXTE.md                        # Notes techniques du projet
├── OBJECTIF_FINAL.md                  # Syntaxe cible
└── src/
    ├── main.rs                          # CLI : --compile, --executer, --aide
    ├── analyseur_lexical/               # Lexer (tokenisation + indentation)
    │   ├── mod.rs
    │   └── jeton.rs
    ├── analyseur_syntaxique/            # Parseur (tokens → AST)
    │   └── mod.rs
    ├── arbre_syntaxique/                # Définitions AST
    │   └── mod.rs
    └── generateur_c/                    # Générateur de code C
        └── mod.rs
```

## Installation

### Prérequis

- **Rust** (cargo) — pour compiler le compilateur
- **GCC ou Clang** — pour compiler le code C généré

```bash
# Vérifier l'installation
rustc --version
gcc --version
```

### Compiler le compilateur

```bash
cd Lopos/lps_code/
cargo build --release
```

## Utilisation

### Commandes

```bash
lopos --compile <fichier.lps>     # Compile en executable C
lopos --executer <fichier.lps>    # Compile et execute directement
lopos --aide                      # Affiche cette aide
lopos --version                   # Affiche la version
```

### Exemple rapide

```bash
# Compiler
lopos --compile mon_programme.lps

# Compiler et exécuter en une commande
lopos --executer mon_programme.lps
```

## Syntaxe du langage

### Types de base

| Type | Description | Exemple |
|------|-------------|---------|
| `entier` | Nombre entier | `42` |
| `decimal` | Nombre décimal | `3.14` |
| `texte` | Chaîne de caractères | `"bonjour"` |
| `booleen` | Vrai ou faux | `vrai`, `faux` |
| `vide` | Absence de type | — |

### Variables

```
var x = 10
var nom: (texte) = "Alice"
var resultat = 5 + 3
var prix: (decimal) = 9.99
```

### Classes

```
classe Personne:
    nom: (texte)
    age: (entier)

    fonc saluer() -> (texte):
        retour "Bonjour, " + soi.nom

    fonc est_majeur() -> (booleen):
        retour soi.age >= 18
```

### Création d'objets

```
var p = Personne { nom: "Alice", age: 30 }
```

### Accès aux champs et méthodes

```
affiche(p.nom)
p.age = 31
```

### Fonctions

```
fonc calculer(a: (entier), b: (entier)) -> (entier):
    retour a + b

fonc principal():
    var resultat = calculer(5, 3)
    affiche(resultat)
```

### Conditions

```
si (x > 10):
    affiche("grand")
sinon:
    affiche("petit")
```

```
si (note >= 16):
    affiche("tres bien")
sinon (note >= 14):
    affiche("bien")
sinon (note >= 12):
    affiche("assez bien")
alors:
    affiche("recalé")
```

### Boucles

```
# Tant que
var i = 0
tantque (i < 10):
    affiche(i)
    i = i + 1

# Pour
pour (var i = 0; i < 10; i = i + 1):
    affiche(i)
```

### Opérateurs

| Opérateur | Description |
|-----------|-------------|
| `+` `-` `*` `/` `%` | Arithmétiques |
| `==` `!=` `<` `>` `<=` `>=` | Comparaison |
| `&&` `\|\|` `!` | Logiques |
| `=` | Affectation |
| `+=` `-=` `*=` `/=` `%=` | Affectation composée |

### Commentaires

```
# Commentaire sur une ligne

/* Commentaire
   sur plusieurs
   lignes */
```

## Compilation

### Pipeline complet

```bash
# 1. Compiler le compilateur Lopos
cargo build --release

# 2. Compiler un programme .lps
lopos --compile mon_programme.lps
# → Génère mon_programme.c et mon_programme (exécutable)

# 3. Exécuter
./mon_programme
```

### Ou en une seule commande

```bash
lopos --executer mon_programme.lps
```

## Code C généré

Le compilateur traduit le code Lopos en C structuré :

| Lopos | C |
|-------|---|
| `classe X` | `typedef struct X { ... } X;` |
| `classe X: \n fonc m():` | `int X_m(X* soi)` |
| `soi.champ` | `(*soi).champ` |
| `affiche(x)` | `printf("%d\n", x)` |
| `var x = 5` | `int x = 5;` |
| `fonc principal():` | `int main()` |

## Exemple complet

```
classe Compteur:
    valeur: (entier)

    fonc incrementer() -> (entier):
        soi.valeur = soi.valeur + 1
        retour soi.valeur

    fonc decrementer() -> (entier):
        soi.valeur = soi.valeur - 1
        retour soi.valeur

fonc fibonacci(n: (entier)) -> (entier):
    si (n <= 0):
        retour 0
    si (n == 1):
        retour 1
    retour fibonacci(n - 1) + fibonacci(n - 2)

fonc principal():
    var c = Compteur { valeur: 0 }
    c.incrementer()
    c.incrementer()
    c.incrementer()
    affiche(c.valeur)
    c.decrementer()
    affiche(c.valeur)
    affiche(fibonacci(10))
```

Produit le code C suivant :

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct Compteur {
    int valeur;
} Compteur;

int Compteur_incrementer(Compteur* soi) {
    (*soi).valeur = ((*soi).valeur + 1);
    return (*soi).valeur;
}

int Compteur_decrementer(Compteur* soi) {
    (*soi).valeur = ((*soi).valeur - 1);
    return (*soi).valeur;
}

int fibonacci(int n) {
    if ((n <= 0)) {
        return 0;
    }
    if ((n == 1)) {
        return 1;
    }
    return (fibonacci((n - 1)) + fibonacci((n - 2)));
}

int main() {
    Compteur c = (Compteur){ .valeur = 0 };
    Compteur_incrementer(&c);
    Compteur_incrementer(&c);
    Compteur_incrementer(&c);
    printf("%d\n", c.valeur);
    Compteur_decrementer(&c);
    printf("%d\n", c.valeur);
    printf("%d\n", fibonacci(10));
}
```

## Tests

```bash
# Exécuter tous les tests
cargo test

# Tests avec sortie détaillée
cargo test -- --nocapture
```

## Limitations actuelles

- Pas de gestion des chaînes de caractères dynamiques (pas de `malloc`/`free`)
- Pas de tableaux
- Pas de gestion d'erreurs avancée
- L'inférence de type est basique
- Pas d'import de modules

## Développement

```bash
# Compiler en mode debug
cargo build

# Exécuter
cargo run

# Vérifier sans compiler
cargo check

# Formater le code
cargo fmt

# Analyser le code
cargo clippy
```

## Résumé des mots-clés

| Mot-clé | Usage |
|---------|-------|
| `classe` | Définir une classe |
| `fonc` | Définir une fonction ou méthode |
| `var` | Déclarer une variable |
| `si` | Condition |
| `sinon` | Branche alternative |
| `alors` | Branche par défaut finale |
| `tantque` | Boucle tant que |
| `pour` | Boucle pour |
| `retour` | Retourner une valeur |
| `soi` | Référence à l'objet courant |
| `affiche` | Afficher une valeur |
| `saisie` | Saisie utilisateur |
| `entier` | Type entier |
| `decimal` | Type décimal |
| `texte` | Type chaîne |
| `booleen` | Type booléen |
| `vide` | Type vide |
| `vrai` | Valeur vraie |
| `faux` | Valeur fausse |
| `nulle` | Valeur nulle |
