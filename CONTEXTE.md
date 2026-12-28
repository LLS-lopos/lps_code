# Contexte du projet Lopos

## Qu'est-ce que c'est ?
Lopos est un langage de programmation orienté objet construit avec rust et compilé via du code C.

Syntaxe style Python (blocs par indentation) avec mots-clés en français.

## Structure du compilateur
```
demo.lps                             # fichier de test
src/
├── main.rs                          # CLI : --compile, --executer, --aide
├── analyseur_lexical/               # Lexer (tokenisation + indentation)
│   ├── mod.rs
│   └── jeton.rs
├── analyseur_syntaxique/            # Parseur (tokens → AST)
│   └── mod.rs
├── arbre_syntaxique/                # Définitions AST (types, expressions, instructions)
│   └── mod.rs
└── generateur_c/                    # Générateur de code C
    └── mod.rs
```

## Syntaxe supportée
- **Types** : `entier`, `decimal`, `texte`, `booleen`, `vide`
- **Variables** : `var x = 5`, `var x: (entier) = 5`
- **Fonctions** : `fonc nom():`, `fonc nom(a: (entier)) -> (entier):`
- **Classes** : `classe Nom:`, champs `nom: (type)`, méthodes `fonc ...`
- **Conditions** : `si (cond):`, `sinon (cond):`, `alors:` (else final)
- **Boucles** : `tantque (cond):`, `pour i dans range(10):`, `pour elem dans liste:`
- **Opérateurs** : `+ - * / %`, `== != < > <= >=`, `&& || !`, `+= -= *= /=`
- **Objets** : `var o = Classe { champ: val }`, `o.methode()`, `soi.champ`
- **Affichage** : `affiche(expr)`
- **Saisie** : `var x = saisie("prompt")`, `saisie_nombre("prompt")`
- **Saisie nombre** : `saisie_nombre("prompt")` retourne `decimal` par défaut, `var x: (entier) = saisie_nombre("prompt")` pour entier
- **Mots-clés logiques** : `et` (&&), `ou` (||), `est` (==), `nestpas` (!=), `quitter` (break)
- **Tableaux** : `var tab = [1, 2, 3]`, `var tab: (tableau(entier)) = [1, 2, 3]`, `tab[0]`, `tableau(entier)`
- **Listes dynamiques** : `liste()`, `ajoute(liste, x)`, `taille(liste)`, `supprime(liste, i)`, `liste[i]`
- **Dictionnaires** : `{"cle": valeur, ...}`, `d.cle("key")`, `d.cle("key") = val`, `d.valeur()`, `dictionnaire()`, `(dictionnaire(type_cle, type_valeur))`
- **Formatage** : `retour()` (`\n`), `tab()` (`\t`) pour formater la sortie
- **Type classe** : `fonc attaque(cible: (classe)) -> (entier)` pour polymorphisme
- **Imports** : `import (mon_module)`, `dans (module) import (sym1, sym2)`, support des chemins relatifs (`../module`, `dos/sous_dos/module`)

## Pipeline de compilation
1. **Lexer** → tokenise le source, gère l'indentation (`DebutBloc`/`FinBloc`)
2. **Parseur** → construit l'AST (arbre syntaxique)
3. **Générateur C** → traduit l'AST en code C structuré
4. **GCC** → compile le C en exécutable

## Commandes
```bash
cargo build --release              # Compiler le compilateur
lopos -c fichier.lps             # Compiler fichier.lps en executable
lopos -e fichier.lps             # Compiler et exécuter fichier.lps
lopos --aide                     # Afficher l'aide
lopos --version                  # Afficher la version
cargo test                       # Lancer les tests (20+ tests)
```

## État actuel
- ✅ Lexer complet avec gestion d'indentation
- ✅ Parseur complet (classes, fonctions, conditions, boucles)
- ✅ Générateur C fonctionnel
- ✅ Compilation et exécution réussies
- ✅ CLI avec `-c`, `-e`, `--aide` et `--version`
- ✅ Support de la saisie utilisateur avec `saisie()`
- ✅ Support des tableaux avec `tableau(type)`
- ✅ Support de `saisie_nombre` pour entiers et décimaux (double par défaut)
- ✅ Support des classes avec méthodes et `soi`
- ✅ Support des listes dynamiques (`liste()`, `ajoute()`, `taille()`, `supprime()`)
- ✅ Support des listes avec types génériques (int, double, char*)
- ✅ Opérateurs d'affectation composés (`+=`, `-=`, `*=`, `/=`)
- ✅ Dictionnaires (littéraux, `.cle()`, `.valeur()`)
- ✅ Imports de modules (`import`, `dans ... import`, chemins relatifs, cycles)
- ✅ `--init` (dossier, `<nom>.lps`, Makefile)

## Limites connues
- **Imports** (`resoudre_imports` dans `src/main.rs`) : fusion dans un espace de noms plat, sans détection de collision ; seules les classes et fonctions sont importées ; le chemin est résolu relativement au fichier courant, sans recherche dans un `PATH` ni gestion de paquets.
- **Dictionnaires** (`types_dicts` dans `src/generateur_c/mod.rs`) : type de valeur déduit de la première paire (ou `int` si vide), stocké par nom de variable ; pas de vérification de type à l'insertion, clés limitées aux chaînes.
- **Erreurs** : positions ligne/colonne fiables côté lexer/parseur, mais messages sans position pour les erreurs de génération et d'imports.
- **Artefacts** : `*.c` et exécutables générés sont ignorés par `.gitignore` ; les fichiers `.lps` sources restent suivis.

## Prochaines étapes possibles
- [x] ajouter implémentation mots clé (ou/et/est/nestpas) respectivement pour (||/&&/==/!=)
- [x] Support des tableaux
- [x] Support des listes (comme dans python)
- [x] Support de `retour()` et `tab()` pour le formatage
- [x] Support des dictionnaires (comme dans python)
- [ ] Support du principe de composition pour les classes (comme dans python)
- [x] ajout commande --init <nom-de-projet> pour initialisez un projet (créer le dossier, allez dans ce dossier, créer le fichier lps du même nom, créer un fichier Makefile)
- [ ] ajouter implémentation d'un nouveau type "classeur" (toutes les ID des ligne ont toujours le même type (nombre infini de ligne possible), le nombre de collone est défini à la création du classeur et chaque collone peut avoir un type différent) ce nouveau type à pour objectif d'être utilisez pour ranger proprement une grande quantité de donné à enregistrer comme pour le paradigme (DOD data oriented design)
- [x] Import de modules : `import (chemin/module)`, `dans (module) import (sym1, sym2)`
- [ ] Chaînes de caractères dynamiques (malloc/free)
- [ ] Meilleure gestion des erreurs
- [ ] Types génériques
- [ ] ajouter un générateur de code assembly
- [ ] choix du code générer (lopos -c -asm fichier.lps)

## Notes techniques
- `soi` en C devient `(*soi)` pour les accès champs, `soi->` dans les signatures
- `principal()` est renommé `main()` dans le C généré
- Les méthodes C : `Classe_methode(Classe* soi, params...)`
- Les appels de méthodes : `Classe_methode(&objet, args...)`
- L'inférence de type des variables est faite avant la génération pour résoudre les appels de méthodes
- Types primitifs (int, double, char*) passés par valeur dans les fonctions
- Types classes passés par pointeur dans les fonctions

## Dictionnaires (implémentation C)
- `DictInterne` : structure avec `char** cles`, `void** valeurs`, `int taille`, `int capacite`
- `dict_creer()` : alloue et initialise un dictionnaire vide
- `dict_set_int/double/char_ptr/str` : insère ou met à jour une paire clé-valeur avec le bon typage
- `dict_get_int/double/char_ptr/str` : récupère une valeur par sa clé avec cast approprié
- `dict_valeurs_int/double/char_ptr/str` : retourne toutes les valeurs sous forme de liste dynamique typée
- Les valeurs `int` sont stockées via `(void*)(size_t)val` (encodées dans le pointeur)
- Les valeurs `double` sont stockées via un pointeur alloué sur le tas (`double*`)
- Les valeurs `char*` sont stockées directement comme pointeur
- `.cle("key")` est détecté dans le générateur en cherchant `AccesChamp { champ: "cle" }` sur une variable de type dictionnaire
- `.valeur()` retourne toutes les valeurs sous forme de liste typée (utilise `dict_valeurs_TYPE`)
