# Lopos — Guide d'utilisation

## Présentation

Lopos est un langage de programmation orienté objet compilé vers le langage C. Il offre une syntaxe claire en français avec des blocs définis par l'indentation (style Python).

## Structure du projet

```
Lopos/lps_code/
├── Cargo.toml
├── demo.lps                           # Exemple complet
├── test_rpg_classe.lps               # Exemple RPG
├── t1.lps                            # Test fonctions
├── README.md                          # Ce fichier
├── CONTEXTE.md                       # Notes techniques du projet
└── src/
    ├── main.rs                       # CLI
    ├── analyseur_lexical/            # Lexer
    ├── analyseur_syntaxique/         # Parseur
    ├── arbre_syntaxique/            # AST
    └── generateur_c/                # Générateur C
```

## Installation

### Prérequis

- **Rust** (cargo)
- **GCC ou Clang**

```bash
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
lopos -c <fichier.lps>    # Compile en executable C
lopos -e <fichier.lps>     # Compile et execute directement
lopos --aide               # Affiche l'aide
lopos --version            # Affiche la version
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
| `tableau(type)` | Tableau | `[1, 2, 3]` |
| `classe` | Type polymorphe | `cible: (classe)` |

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

### Méthodes et champs

```
affiche(p.nom)
p.saluer()
```

### Boucles

```
tantque (i < 10):
    i = i + 1

pour (var i = 0; i < 10; i = i + 1):
    affiche(i)
```

### Conditions

```
si (age >= 18):
    affiche("majeur")
sinon (age < 10):
    affiche("enfant")
alors:
    affiche("ados")
```

### Opérateurs

| Opérateur | Description |
|----------|-------------|
| `+` | Addition |
| `-` | Soustraction |
| `*` | Multiplication |
| `/` | Division |
| `%` | Modulo |
| `==`, `est` | Égalité |
| `!=`, `nestpas` | Différence |
| `<` | Plus petit |
| `>` | Plus grand |
| `<=` | Plus petit ou égal |
| `>=` | Plus grand ou égal |
| `&&`, `et` | ET logique |
| `||`, `ou` | OU logique |
| `!`, `non` | NON logique |

### Saisie utilisateur

```
var nom = saisie("Votre nom: ")
var age = saisie_nombre("Votre âge: ")
var prix: (decimal) = saisie_nombre("Prix: ")
```

## Compilation

### Pipeline

```bash
# Compiler
lopos -c mon_programme.lps
./mon_programme

# Compiler et exécuter
lopos -e mon_programme.lps
```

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

Résultat : `3`, `2`, `55`

## Tests

```bash
cargo test
```

## Résumé des mots-clés

| Mot-clé | Usage |
|---------|-------|
| `classe` | Définir une classe |
| `fonc` | Définir une fonction ou méthode |
| `var` | Déclarer une variable |
| `si` | Condition |
| `sinon` | Branche alternative |
| `alors` | Branche par défaut |
| `tantque` | Boucle tant que |
| `pour` | Boucle pour |
| `retour` | Retourner une valeur |
| `soi` | Référence à l'objet courant |
| `affiche` | Afficher une valeur |
| `saisie` | Saisie texte |
| `saisie_nombre` | Saisie nombre |
| `entier` | Type entier |
| `decimal` | Type décimal |
| `texte` | Type chaîne |
| `booleen` | Type booléen |
| `vide` | Type vide |
| `vrai` | Valeur vraie |
| `faux` | Valeur fausse |
| `nulle` | Valeur nulle |
| `et` | ET logique |
| `ou` | OU logique |
| `est` | Égalité |
| `nestpas` | Différence |
| `quitter` | Quitter une boucle |
| `tableau` | Type tableau |