# Exemples Lopos

Dossier d'exemples couvrant les cas d'utilisation du langage Lopos.
Tous les programmes exécutables ci-dessous (sauf les modules dans `imports/modules/`)
compilent et produisent la **même sortie** avec les deux backends (`--compile-c` par
défaut et `--compile-asm`), avec code de retour `0`.

## Lancer un exemple

Depuis la racine du dépôt :

```bash
lopos -e exemples/01_variables_et_types.lps
lopos --compile-asm -e exemples/01_variables_et_types.lps
```

Pour compiler sans exécuter (`<nom>.c` ou `<nom>.s` + exécutable `<nom>` sont
générés à côté du `.lps`) :

```bash
lopos -c exemples/06_fonctions_arguments.lps && ./exemples/06_fonctions_arguments
lopos --compile-asm exemples/06_fonctions_arguments.lps && ./exemples/06_fonctions_arguments
```

### Compiler un programme qui utilise des imports

On compile le **fichier principal** (celui qui contient `principal()` et les
instructions `import`/`dans ... importer ...`). Le compilateur résout
automatiquement les modules référencés : les chemins sont relatifs au fichier
courant, l'extension `.lps` est optionnelle.

```bash
# Depuis la racine du dépôt
lopos -c exemples/imports/13_importer_all.lps
./exemples/imports/13_importer_all

# Avec le backend ASM
lopos --compile-asm exemples/imports/14_importer_symboles.lps
./exemples/imports/14_importer_symboles

# Nom de module contenant un espace
lopos -e exemples/imports/17_importer_nom_avec_espaces.lps
```

Les fichiers de `exemples/imports/modules/` sont des bibliothèques (pas de
`principal()`), ils ne sont pas compilés directement : c'est le programme qui les
importe qui l'est. Dans un `Makefile` généré par `lopos --init`, on les déclare
dans `MODULES := ...` (dépendances), jamais dans `FICHIER := ...` (points d'entrée).

## Sommaire

| Fichier | Fonctionnalités couvertes |
|---------|---------------------------|
| `01_variables_et_types.lps` | `var`, inférence, annotations `(entier)`, `(decimal)`, `(texte)`, `(booleen)`, réaffectation, commentaires UTF-8 |
| `02_operateurs.lps` | `+ - * / %`, négation, `== != < > <= >=`, `est` / `nestpas`, `et` / `ou` / `!` / `non`, `+= -= *= /=` / `%=`, opérations mixtes `decimal`/`entier` |
| `03_conditions.lps` | `si`, `sinon (condition)`, `sinon`, `alors` |
| `04_boucles.lps` | `tantque`, `pour ... dans range(1/2/3 args)`, `quitter` |
| `05_fonctions_sans_arguments.lps` | fonction sans paramètre, avec/sans `retour` |
| `06_fonctions_arguments.lps` | **arguments de fonction** : 1 à 6 paramètres, types primitifs (dont `(texte)`) et objets, retour typé, récursion, appels imbriqués |
| `07_classes_et_methodes.lps` | `classe`, champs, `soi`, méthodes avec arguments `(texte)`/numériques, passage d'objet, `Nouveau` |
| `08_listes.lps` | `liste()`, `ajoute()`, `taille()`, `pour ... dans`, indexage `l[i]`, `supprime()` sur listes `int`/`texte`/`decimal` |
| `09_tableaux.lps` | littéral `[...]`, annotation `(tableau(...))`, lecture/écriture `t[i]` |
| `10_dictionnaires.lps` | `{}`, `dictionnaire()`, `.cle()`, `.valeur()`, valeurs `int`/`texte`/`decimal` |
| `11_saisie.lps` | `saisie()`, `saisie_nombre()` avec `(entier)` et `(decimal)` |
| `12_formatage.lps` | concaténation de texte et de nombres, `retour()` et `tab()` |
| `imports/13_importer_all.lps` | `dans "..." importer _all` |
| `imports/14_importer_symboles.lps` | `dans "..." importer "sym1, sym2"` + sous-dossier |
| `imports/15_import_ancien.lps` | `import (module)` et `dans (module) import (sym1, sym2)` |
| `imports/sous_dossier/16_import_relatif_parent.lps` | chemin relatif `../` |
| `imports/17_importer_nom_avec_espaces.lps` | import d'un module dont le nom de fichier contient un espace |
| `imports/modules/*.lps` | modules importés (pas de `principal`, non exécutables seuls) |

### Entrée de `11_saisie.lps`

```bash
printf 'Alice\n20\n3.5\n' | lopos -e exemples/11_saisie.lps
```

## Limites connues du compilateur

Ces limitations restent documentées dans `PLAN.md` (P12) ; les exemples les évitent
volontairement pour rester exécutables sur les deux backends :

- **Noms réservés** : `tab`, `vide`, `taille`, `entier`, `non`, etc. sont des mots-clés
  et ne peuvent pas servir de noms de variables ; `retour` (valeur) et `tab()` (formatage)
  partagent un mot-clé avec des usages distincts.
- **Backend ASM** : les arguments supplémentaires sont transmis sur la pile
  (y compris `soi` pour une méthode) ; pas de `modulo` sur `decimal` ; `affiche()` d'une expression de
  multiplication décimale correctement typée fonctionne, mais l'affichage direct
  d'un pointeur brut (liste/dictionnaire via `affiche(d.valeur())`) dépend de
  l'allocateur et n'est pas garanti identique entre backends.

Le backend ASM cible Linux, macOS et Windows en x86-64. Utilisez
`--cible macos` ou `--cible windows` pour générer un objet destiné à cet OS
depuis une autre plateforme ; l'édition de liens finale doit être réalisée avec
les outils de la plateforme cible. Dans un Makefile généré, cela correspond à
`make build_asm ASM_CIBLE=macos` ou `make build_asm ASM_CIBLE=windows`.
