# Lopos — Guide d'utilisation

## Présentation

Lopos est un langage de programmation orienté objet construit avec Rust, avec deux backends de compilation : C (`gcc`, défaut) et assembleur x86-64 multi-plateforme. Il offre une syntaxe claire en français avec des blocs définis par l'indentation (style Python).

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
    ├── main.rs                       # CLI (frontend commun + dispatch backend)
    ├── analyseur_lexical/            # Lexer
    ├── analyseur_syntaxique/         # Parseur
    ├── analyse_semantique/           # Inférence de types partagée
    ├── arbre_syntaxique/            # AST
    ├── generateur/                  # Trait Generateur
    ├── generateur_c/                # Backend C
    └── generateur_asm/              # Backend ASM x86-64 multi-plateforme
```

## Installation

### Prérequis

- **Rust** (cargo)
- **GCC ou Clang** (backend C, défaut)
- **as/ld ou Clang** pour le backend ASM x86-64 (Linux, macOS ou Windows)

Prérequis par plateforme :

| Plateforme | Backend C | Backend ASM |
|------------|-----------|-------------|
| Linux | `gcc` | `as`, `ld` |
| macOS | `clang` (ou `gcc`) | `clang`, `ld` |
| Windows MSVC | `clang`, `lld-link` et `kernel32.lib` | `clang`, `lld-link` |
| Windows MinGW/Git Bash | `gcc` et `clang` | `clang`, `gcc` et `libkernel32.a` |

Sur Windows MinGW, `lld-link` peut échouer si `kernel32.lib` n'est pas
installé. Lopos utilise alors automatiquement le fallback `gcc -nostdlib`
avec `-lkernel32`.

```bash
rustc --version
gcc --version
as --version
ld --version
```

### Compiler le compilateur

```bash
cd Lopos/lps_code/
cargo build --release
```

## Utilisation

### Commandes

```bash
lopos --compile-c <fichier.lps>      # Compile via C (defaut, alias --cc / -c)
lopos --compile-asm <fichier.lps>    # Compile via ASM x86-64 (alias --casm)
lopos -e <fichier.lps>               # Compile en C et execute
lopos --compile-asm -e <fichier.lps> # Compile en ASM et execute
lopos --init <nom-projet>            # Initialise un nouveau projet Lopos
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
| `dictionnaire(cle, valeur)` | Dictionnaire clé-valeur | `{"un": 1, "deux": 2}` |
| `option(type)` | Valeur présente ou absente | `option(entier)` |
| `resultat(succès, erreur)` | Résultat ou erreur typée | `resultat(entier, texte)` |
| `faible(type)` | Référence non propriétaire | `faible(Noeud)` |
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
| `%=` | Modulo et affectation |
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

### Dictionnaires

Les dictionnaires stockent des paires clé-valeur avec une syntaxe proche de Python :

```
# Création avec littéral
var d = {"un": 1, "deux": 2, "trois": 3}

# Création vide
var d = {}
var d = dictionnaire()

# Accès et modification
affiche(d.cle("un"))         # 1
d.cle("un") = 42
affiche(d.cle("un"))         # 42

# Récupérer toutes les valeurs (liste)
var valeurs = d.valeur()
pour v dans valeurs:
    affiche(v)

# Type annotation
var d: (dictionnaire(texte, entier)) = {}
```

**Gestion des types :** le type des valeurs est inféré à partir de la première paire du littéral (ou `int` par défaut pour `dictionnaire()` / `{}`). Il est mémorisé par variable : toutes les valeurs d'un même dictionnaire doivent partager ce type. Les `dict_set_TYPE` / `dict_get_TYPE` en C sont choisis automatiquement (`int`, `double`, `char*` ; sinon `dict_set_str` / `dict_get_str`). Les clés sont des textes.

### Imports de modules

```lps
# Syntaxe avec importer (chemin entre guillemets, extension .lps implicite)
dans "mon fichier" importer _all
dans "mon fichier" importer "ma_fonction_1, ma_fonction_2"

# Syntaxe historique
import (math)
dans (math) import (addition, Compteur)

# Chemins relatifs (sous-dossiers et ../)
dans "sous_dossier/mon_module" importer _all
import (../bib/utils)
```

`_all` importe toutes les classes et fonctions du module ; une chaîne de symboles séparés par des virgules n'importe que les symboles demandés (une erreur est retournée si l'un d'eux est introuvable). Le chemin est résolu relativement au fichier courant (l'extension `.lps` est ajoutée si absente, les espaces, sous-dossiers et `../` sont supportés). Les imports sont résolus avant la génération, une seule fois par module (les cycles sont donc tolérés).

### Formatage

```
affiche("Texte" + retour())  // Texte avec retour à la ligne
affiche("Colonne1" + tab() + "Colonne2")  // Texte avec tabulation
```

## Compilation

### Pipeline

Le frontend (lexer → parseur → résolution des imports) est commun aux deux backends.
Le backend choisi génère `<nom>.c` (compilé par `gcc`) ou `<nom>.s` (assemblé et lié avec les outils de la plateforme) ; dans les deux cas l'exécutable produit est `<nom>`.

```bash
# Backend C (par défaut)
lopos --compile-c mon_programme.lps
./mon_programme

# Backend ASM x86-64
lopos --compile-asm mon_programme.lps
./mon_programme

# Compiler et exécuter
lopos -e mon_programme.lps
lopos --compile-asm -e mon_programme.lps
```

**Backend ASM x86-64 :** Linux, macOS et Windows sont pris en charge. Le runtime utilise les syscalls Linux, `libSystem` sur macOS et `kernel32` (`ReadFile`/`WriteFile`/`ExitProcess`) sur Windows. Sous Windows, les programmes sans `argc/argv` utilisent `lld-link` puis le fallback MinGW (`gcc` + `libkernel32.a`) sans CRT ; un `principal(argc, argv)` utilise le CRT via Clang ou GCC. Le code assembleur est généré pour l'OS hôte par défaut ; une cible explicite peut être demandée avec `--cible linux|macos|windows` (l'assemblage croisé produit un fichier objet, l'édition de liens finale doit alors être faite avec les outils de la cible). Les fonctions ASM acceptent plus de six arguments grâce au passage des arguments supplémentaires sur la pile. `principal` peut recevoir `argc` et `argv` avec `principal(argc: (entier), argv: (tableau(texte))):`. Il n'y a pas de FFI Lopos externe. Les limites restantes sont le `modulo` sur `decimal` et l'affichage d'un pointeur brut (liste/dictionnaire via `affiche(d.valeur())`) qui dépend de l'allocateur. Les opérations mixtes `entier`/`decimal` sont promues automatiquement vers `decimal`, et les listes typées (`int`, `double`, `char*`) supportent l'indexage `l[i]`, `pour ... dans` et `supprime()` de façon identique sur les deux backends.

Exemples :

```bash
lopos --compile-asm programme.lps
lopos --compile-asm --cible macos programme.lps
lopos --compile-asm --cible windows programme.lps
```

### Projet généré par `--init`

`lopos --init <nom-projet>` crée `<nom>/<nom>.lps` et un `Makefile` avec :

- `FICHIER := <nom>` — points d'entrée (contenant `principal()`) à compiler ;
- `MODULES :=` — fichiers `.lps` importés, déclarés comme dépendances de `build_c` / `build_asm` ;
- `ASM_CIBLE ?=` — cible ASM optionnelle (`linux`, `macos` ou `windows`) ;
- cibles `build_c`, `build_asm`, `clear`, `run` (`lopos ... && rm -f ...` pour conserver les fichiers générés en cas d'erreur de compilation).

Un module importé (par ex. `classes.lps`) se met dans `MODULES`, pas dans `FICHIER`.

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

### Méthode 5 : Installation Windows

Dans **PowerShell**, depuis le dossier du projet :

```powershell
cd C:\Lopos\lps_code

# Compiler et installer lopos.exe dans %USERPROFILE%\.cargo\bin
cargo build --release
cargo install --path . --locked --force

# Vérifier l'installation
lopos.exe --version
```

`cargo install` copie automatiquement `lopos.exe` dans :

```text
C:\Users\<Utilisateur>\.cargo\bin\lopos.exe
```

Ce dossier est normalement ajouté au `PATH` lors de l'installation de Rust.
Si `lopos.exe` n'est pas reconnu, ajoutez-le temporairement dans PowerShell :

```powershell
$env:Path += ";$env:USERPROFILE\.cargo\bin"
lopos.exe --version
```

Depuis **Git Bash**, les commandes équivalentes sont :

```bash
cd /c/Lopos/lps_code
cargo build --release
cargo install --path . --locked --force
lopos.exe --version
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
| `%=` | Modulo et affectation |
| `non` | NON logique |
| `tableau` | Type tableau statique |
| `liste` | Créer une liste dynamique |
| `dictionnaire` | Créer un dictionnaire ou type dictionnaire |
| `cle` | Accéder à une clé d'un dictionnaire |
| `valeur` | Récupérer les valeurs d'un dictionnaire |
| `ajoute` | Ajouter un élément à une liste |
| `taille` | Obtenir la taille d'une liste |
| `supprime` | Supprimer un élément par index |
| `retour` | Caractère retour à la ligne (`\n`) |
| `tab` | Caractère tabulation (`\t`) |
| `import` | Importer un module entier |
| `dans`, `importer`, `_all` | Import total ou sélectif depuis un module (`dans "fichier" importer _all` / `"sym1, sym2"`) |

## Limites connues

- **Imports** : les classes et fonctions importées sont fusionnées dans un espace de noms unique (les doublons de même nom sont ignorés, les collisions entre définitions distinctes ne sont pas détectées). Seules les classes et fonctions de premier niveau sont importables, pas les variables globales ni les alias.
- **Dictionnaires** : pas de vérification statique des types de clés/valeurs ; le type de valeur est fixé par la première entrée et les clés doivent être des chaînes. `.valeur()` retourne une liste dynamique typée selon le type de valeur mémorisé.
- **Erreurs** : les erreurs lexicales, syntaxiques et sémantiques indiquent la ligne et la colonne. Les erreurs du générateur C et de la résolution d'imports restent des messages textuels sans position source.
- **Mémoire** : les chaînes, listes et dictionnaires générés ne sont pas libérés explicitement (pas de `free` sur les données allouées).
- **Option/résultat** : les types `option(...)` et `resultat(...)` peuvent être déclarés. Les constructeurs `option_vide()`, `option_valeur(x)`, `succes(x)` et `echec(x)`, les tests `option_est_present(x)` et `resultat_est_succes(x)`, les lectures typées `option_lire_entier`, `option_lire_decimal` et `option_lire_texte`, ainsi que `propager(resultat)` sont disponibles. La propagation implicite des erreurs reste à ajouter.
- **Références faibles** : `faible(Type)` est l'annotation prévue pour les champs qui ne doivent pas retenir leur objet cible, et `faible_ref(objet)` crée une référence non propriétaire. La vérification runtime complète sera activée avec la gestion mémoire des classes.
- **ARC** : les handles `option/resultat` disposent maintenant d'un compteur de références dans les runtimes C et ASM, avec gestion automatique des affectations, des variables locales explicitement typées, des paramètres et des retours de fonctions. Le branchement aux classes, textes, listes et dictionnaires reste à finaliser.
- **Typage** : les déclarations, affectations et littéraux de classes vérifient maintenant la compatibilité des types et rejettent les champs inconnus.
- **Tableaux** : les indices non entiers et les indices constants hors limites sont rejetés par l'analyse sémantique lorsque la taille du tableau est connue.

### Exemples de référence

Les exemples minimaux et exécutables de la Phase 0 sont dans
`exemples/phase0/`. Ils montrent la forme recommandée d'un programme Lopos :

```lopos
fonc principal():
    var message: (texte) = "Bonjour Lopos"
    affiche(message)
```

Un exemple peut être compilé avec les deux backends :

```bash
lopos --compile-c exemples/phase0/01_socle.lps
lopos --compile-asm exemples/phase0/01_socle.lps
```

### Diagnostics sémantiques

Les contrôles communs aux backends C et ASM vérifient notamment l'arité des
appels, le type des arguments et la compatibilité des valeurs retournées. Les
erreurs sont présentées avec la position de déclaration de la fonction ou de la
méthode analysée :

```text
Erreur à la ligne 4, colonne 1 : Argument incompatible dans 'addition' :
'int' attendu, 'char*' trouve
```
