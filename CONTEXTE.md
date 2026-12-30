# Contexte du projet Lopos

## Qu'est-ce que c'est ?
Lopos est un langage de programmation orienté objet construit avec Rust, compilable vers du code C (`gcc`, défaut) ou vers de l'assembleur x86-64 Linux/macOS/Windows.

Syntaxe style Python (blocs par indentation) avec mots-clés en français.

## Structure du compilateur
```
demo.lps                             # fichier de test
src/
├── main.rs                          # CLI : analyser_args, frontend commun, dispatch backend
├── analyseur_lexical/               # Lexer (tokenisation + indentation)
│   ├── mod.rs
│   └── jeton.rs
├── analyseur_syntaxique/            # Parseur (tokens → AST)
│   └── mod.rs
├── analyse_semantique/              # EnvironnementTypes + inférence partagée
│   └── mod.rs
├── arbre_syntaxique/                # Définitions AST (types, expressions, instructions)
│   └── mod.rs
├── generateur/                      # Trait Generateur
│   └── mod.rs
├── generateur_c/                    # Backend C (gcc)
│   └── mod.rs
└── generateur_asm/                  # Backend ASM x86-64 multi-OS + runtime natif
    ├── mod.rs
    └── runtime.rs
```

## Syntaxe supportée
- **Types** : `entier`, `decimal`, `texte`, `booleen`, `vide`
- **Variables** : `var x = 5`, `var x: (entier) = 5`
- **Fonctions** : `fonc nom():`, `fonc nom(a: (entier)) -> (entier):`
- **Classes** : `classe Nom:`, champs `nom: (type)`, méthodes `fonc ...`
- **Conditions** : `si (cond):`, `sinon (cond):`, `alors:` (else final)
- **Boucles** : `tantque (cond):`, `pour i dans range(10):`, `pour elem dans liste:`
- **Opérateurs** : `+ - * / %`, `== != < > <= >=`, `&& || !`, `+= -= *= /= %=`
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
- **Imports** : `dans "mon fichier" importer _all` / `dans "mon fichier" importer "sym1, sym2"` et syntaxe historique `import (mon_module)`, `dans (module) import (sym1, sym2)` ; chemins relatifs (`../module`, `dos/sous_dos/module`), `.lps` implicite, espaces supportés

## Pipeline de compilation
1. **Lexer** → tokenise le source, gère l'indentation (`DebutBloc`/`FinBloc`)
2. **Parseur** → construit l'AST (arbre syntaxique)
3. **`resoudre_imports`** → fusionne les modules importés (frontend commun)
4. **Backend sélectionné** (`impl Generateur`) :
   - `GenerateurC` → `.c` + `gcc` → `<nom>`
   - `GenerateurAsm` → `.s` + assembleur/éditeur de liens de la plateforme → `<nom>` (runtime natif)

## Commandes
```bash
cargo build --release                 # Compiler le compilateur
lopos --compile-c fichier.lps         # Compiler en C (défaut, alias --cc / -c / --compile)
lopos --compile-asm fichier.lps       # Compiler via le backend ASM x86-64 (alias --casm)
lopos --compile-asm --cible macos fichier.lps
lopos --compile-asm --cible windows fichier.lps
lopos -e fichier.lps                  # Compiler en C et exécuter
lopos --compile-asm -e fichier.lps    # Compiler en ASM et exécuter
lopos --aide                          # Afficher l'aide
lopos --version                       # Afficher la version
cargo test                            # Lancer les tests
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
- ✅ Imports de modules (`import`, `dans ... import`, `dans "..." importer _all` / `"sym1, sym2"`, chemins relatifs, cycles)
- ✅ `--init` (dossier, `<nom>.lps`, Makefile)
- ✅ Double backend C + ASM x86-64 (`src/generateur/`, `src/generateur_asm/`), runtime natif multi-OS, parité AST et tests différentiels

## Limites connues
- **Imports** (`resoudre_imports` dans `src/main.rs`) : fusion dans un espace de noms plat, sans détection de collision ; seules les classes et fonctions sont importées ; le chemin est résolu relativement au fichier courant, sans recherche dans un `PATH` ni gestion de paquets.
- **Dictionnaires** (`types_dicts` dans `src/generateur_c/mod.rs`) : type de valeur déduit de la première paire (ou `int` si vide), stocké par nom de variable ; pas de vérification de type à l'insertion, clés limitées aux chaînes.
- **Erreurs** : les erreurs lexicales, syntaxiques et sémantiques utilisent des positions ligne/colonne cohérentes. Les erreurs de génération et d'imports restent des messages textuels sans position source.
- **Artefacts** : `*.c`, `*.s`, `*.o` et exécutables générés sont ignorés par `.gitignore` ; les fichiers `.lps` sources restent suivis.
- **Backend ASM** : x86-64 Linux/macOS/Windows, avec runtime adapté (syscalls Linux, `libSystem` macOS, `kernel32` Windows) ; les arguments supplémentaires sont transmis sur la pile, pas de modulo sur `decimal` ; l'affichage direct d'une liste ou des valeurs d'un dictionnaire (`affiche(d.valeur())`) imprime les octets du pointeur (comportement non déterministe entre backends, dû aux `%s` du C). Les opérations mixtes `int`/`double` sont promues via `cvtsi2sd`, et l'indexage/itération/suppression sur listes typées sont alignés avec le backend C. `--cible` permet l'assemblage croisé ; l'objet est ensuite lié sur la plateforme cible.
- **Makefile de `--init`** : `FICHIER` = points d'entrée, `MODULES` = dépendances `.lps` importées ; nettoyage conditionnel `&& rm -f`.

## Prochaines étapes possibles
- [x] ajouter implémentation mots clé (ou/et/est/nestpas) respectivement pour (||/&&/==/!=)
- [x] Support des tableaux
- [x] Support des listes (comme dans python)
- [x] Support de `retour()` et `tab()` pour le formatage
- [x] Support des dictionnaires (comme dans python)
- [ ] Support du principe de composition pour les classes (comme dans python)
- [x] ajout commande --init <nom-de-projet> pour initialisez un projet (créer le dossier, allez dans ce dossier, créer le fichier lps du même nom, créer un fichier Makefile)
- [ ] ajouter implémentation d'un nouveau type "classeur" (toutes les ID des ligne ont toujours le même type (nombre infini de ligne possible), le nombre de collone est défini à la création du classeur et chaque collone peut avoir un type différent) ce nouveau type à pour objectif d'être utilisez pour ranger proprement une grande quantité de donné à enregistrer comme pour le paradigme (DOD data oriented design)
- [x] Import de modules : `import (chemin/module)`, `dans (module) import (sym1, sym2)`, `dans "chemin/module" importer _all`, `dans "chemin/module" importer "sym1, sym2"`
- [ ] Chaînes de caractères dynamiques (malloc/free)
- [ ] Meilleure gestion des erreurs
- [ ] Types génériques
- [x] ajouter un générateur de code assembly (`--compile-asm`)
- [x] choix du code générer (`--compile-c` / `--compile-asm`, `-e` combinable)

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

## Backend ASM (implémentation)
- `_start` aligne `rsp` sur 16, initialise le tas statique (`.bss`), appelle `principal`, puis sort avec `exit` (syscall 60) et le code de retour de `principal`.
- Pile d'évaluation dédiée `r12` (`eval_stack_top`, 8 Mo) pour préserver les valeurs à travers les appels ; `rbp` pour les slots locaux de 8 octets (frame alignée sur 16).
- Registres d'arguments SysV AMD64 (`rdi`, `rsi`, `rdx`, `rcx`, `r8`, `r9`) ; `rax` pour les résultats ; `xmm0`/`xmm1` pour les `decimal` (f64 encodé dans un slot de 8 octets).
- Layout des classes par offsets de 8 octets ; primitifs passés par valeur, classes par pointeur ; `soi` en premier paramètre des méthodes (`Classe_methode`).
- Runtime natif (`src/generateur_asm/runtime.rs`) : `rt_alloc`, `rt_write`/`rt_read_line`, `rt_strlen`/`rt_strcmp`/`rt_strcpy`/`rt_strdup`, `rt_i64_to_cstr`/`rt_f64_to_cstr`, `rt_parse_i64`/`rt_parse_f64`, `rt_concat_ss`, `rt_print_*`, `rt_liste_*`, `rt_dict_*`; appels adaptés à Linux, macOS et Windows.
- `liste()` et les littéraux de liste utilisent la même structure dynamique `{taille, capacite, donnees*}` ; `Tabulation`/`RetourLigne` et les chaînes sont placés dans `.rodata`.
