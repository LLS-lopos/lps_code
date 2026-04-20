# Contexte du projet Lopos

## Qu'est-ce que c'est ?
Lopos est un langage de programmation orienté objet compilé vers le C.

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
- **Boucles** : `tantque (cond):`, `pour (var i=0; i<10; i=i+1):`
- **Opérateurs** : `+ - * / %`, `== != < > <= >=`, `&& || !`, `+= -= *= /=`
- **Objets** : `var o = Classe { champ: val }`, `o.methode()`, `soi.champ`
- **Affichage** : `affiche(expr)`
- **Saisie** : `var x = saisie("prompt")`, `saisie_nombre("prompt")`
- **Saisie nombre** : `saisie_nombre("prompt")` (entier) ou `var x: (decimal) = saisie_nombre("prompt")` (decimal)
- **Mots-clés logiques** : `et` (&&), `ou` (||), `est` (==), `nestpas` (!=), `quitter` (break)
- **Tableaux** : `var tab = [1, 2, 3]`, `var tab: (tableau(entier)) = [1, 2, 3]`, `tab[0]`, `tableau(entier)`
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
- ✅ Support de `saisie_nombre` pour entiers et décimaux
- ✅ Support des classes avec méthodes et `soi`

## Prochaines étapes possibles
- [x] ajouter implémentation mots clé (ou/et/est/nestpas) respectivement pour (||/&&/==/!=)
- [x] Support des tableaux
- [ ] Support des listes (comme dans python)
- [ ] Support des dictionnaires (comme dans python)
- [ ] Support du principe de composition pour les classes (comme dans python)
- [ ] ajouter implémentation d'un nouveau type "classeur"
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