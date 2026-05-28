# Lopos — Guide d'utilisation

## Présentation

Lopos est un langage de programmation orienté objet construit avec rust et compilé via du code C. Il offre une syntaxe claire en français avec des blocs définis par l'indentation (style Python).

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
lopos -c <fichier.lps>      # Compile en executable C
lopos -e <fichier.lps>       # Compile et execute directement
lopos --init <nom-projet>    # Initialise un nouveau projet Lopos
lopos --aide                 # Affiche l'aide
lopos --version              # Affiche la version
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
| `tableau(type)` | Tableau statique | `[1, 2, 3]` |
| `liste(type)` | Liste dynamique | `liste()`, `ajoute(l, x)` |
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

# Boucle pour avec range - de 0 a 9
pour i dans range(10):
    affiche(i)

# Boucle pour avec debut et fin - de 5 a 9
pour i dans range(5, 10):
    affiche(i)

# Boucle pour avec pas - nombres pairs de 0 a 10
pour i dans range(0, 11, 2):
    affiche(i)

# Boucle pour iterer sur une liste
var ma_liste = liste()
ajoute(ma_liste, "un")
ajoute(ma_liste, "deux")
pour elem dans ma_liste:
    affiche(elem)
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
| `+=` | Addition et affectation |
| `-=` | Soustraction et affectation |
| `*=` | Multiplication et affectation |
| `/=` | Division et affectation |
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
var age = saisie_nombre("Votre âge: ")        # Retourne decimal par défaut
var entier: (entier) = saisie_nombre("Entier: ")  # Retourne entier si spécifié
var prix: (decimal) = saisie_nombre("Prix: ")     # Retourne decimal explicite
```

### Tableaux (statiques)

```
var tab = [1, 2, 3]
affiche(tab[0])        // 1
```

### Listes (dynamiques)

Les listes supportent différents types d'éléments :

```
var liste = liste()          # Liste vide
ajoute(liste, 1)          # Ajouter un entier
ajoute(liste, 2.5)         # Ajouter un décimal
ajoute(liste, "texte")    # Ajouter du texte
affiche(taille(liste))      # Nombre d'éléments
affiche(liste[0])          # Accéder par index
supprime(liste, 1)         # Supprime l'élément à l'index 1

# Itérer sur une liste
var lst = liste()
ajoute(lst, 1)
ajoute(lst, 2)
pour elem dans lst:
    affiche(elem)
```

**Types supports :** entiers, décimaux (`decimal`), textes (`texte`) et types personnalisés (classes).
var liste = liste()          // Liste vide
ajoute(liste, 1)          // Ajouter un élément
ajoute(liste, 2)
ajoute(liste, 3)
affiche(taille(liste))     // 3
affiche(liste[0])          // 1
supprime(liste, 1)         // Supprime l'élément à l'index 1
```

### Formatage

```
affiche("Texte" + retour())  // Texte avec retour à la ligne
affiche("Colonne1" + tab() + "Colonne2")  // Texte avec tabulation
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

## Installation

### Méthode 1 : Copier dans /usr/local/bin

```bash
# Compiler le compilateur
cd /home/luderick/Lopos/lps_code && cargo build --release

# Copier le binaire vers un emplacement système
sudo cp /home/luderick/Lopos/lps_code/target/release/lopos /usr/local/bin/

# Vérifier l'installation
lopos --version
```

### Méthode 2 : Lien symbolique

```bash
# Compiler le compilateur
cd /home/luderick/Lopos/lps_code && cargo build --release

# Créer un lien symbolique
sudo ln -s /home/luderick/Lopos/lps_code/target/release/lopos /usr/local/bin/lopos
```

Avantage : mise à jour automatique après recompilation.

### Méthode 3 : PATH utilisateur

Ajoutez dans `~/.bashrc` ou `~/.zshrc` :

```bash
export PATH="/home/luderick/Lopos/lps_code/target/release:$PATH"
```

Puis rechargez le fichier : `source ~/.bashrc`

### Méthode 4 : Via cargo (utilisateur uniquement)

```bash
cargo install --path /home/luderick/Lopos/lps_code --locked
```

---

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
| `dans` | Pour itérer dans range ou liste |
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
| `+=` | Addition et affectation |
| `-=` | Soustraction et affectation |
| `*=` | Multiplication et affectation |
| `/=` | Division et affectation |
| `tableau` | Type tableau statique |
| `liste` | Créer une liste dynamique |
| `ajoute` | Ajouter un élément à une liste |
| `taille` | Obtenir la taille d'une liste |
| `supprime` | Supprimer un élément par index |
| `retour` | Caractère retour à la ligne (`\n`) |
| `tab` | Caractère tabulation (`\t`) |