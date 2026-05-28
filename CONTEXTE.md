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
- **Formatage** : `retour()` (`\n`), `tab()` (`\t`) pour formater la sortie
- **Type classe** : `fonc attaque(cible: (classe)) -> (entier)` pour polymorphisme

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

## Prochaines étapes possibles
- [x] ajouter implémentation mots clé (ou/et/est/nestpas) respectivement pour (||/&&/==/!=)
- [x] Support des tableaux
- [x] Support des listes (comme dans python)
- [x] Support de `retour()` et `tab()` pour le formatage
- [ ] Support des dictionnaires (comme dans python)
- [ ] Support du principe de composition pour les classes (comme dans python)
- [x] ajout commande --init <nom-de-projet> pour initialisez un projet (créer le dossier, allez dans ce dossier, créer le fichier lps du même nom, créer un fichier Makefile)
- [ ] ajouter implémentation d'un nouveau type "classeur" (toutes les ID des ligne ont toujours le même type (nombre infini de ligne possible), le nombre de collone est défini à la création du classeur et chaque collone peut avoir un type différent) ce nouveau type à pour objectif d'être utilisez pour ranger proprement une grande quantité de donné à enregistrer comme pour le paradigme (DOD data oriented design)
- [ ] Chaînes de caractères dynamiques (malloc/free)
- [ ] Import de modules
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
