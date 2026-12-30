# Documentation Lopos — Plan de rédaction

Ce fichier décrit la structure, les catégories et le type d'informations à rédiger pour la documentation du langage Lopos.

---

## 1. Catégories principales

### 1.1 Documentation utilisateur (Langage Lopos)

Destinée aux programmeurs qui utilisent le langage.

| Page | Contenu |
|------|---------|
| **Introduction** | Qu'est-ce que Lopos ? Philosophie, historique court, pourquoi l'utiliser |
| **Installation** | Prérequis (Rust, GCC), compilation du compilateur, configuration PATH |
| **Syntaxe de base** | Types primitifs, variables, opérateurs, expressions |
| **Contrôle de flux** | Conditions (`si`, `sinon`, `alors`), boucles (`tantque`, `pour`), `quitter` |
| **Fonctions** | Déclaration, paramètres, retours, récursion |
| **Classes et objets** | Définition de classes, champs, méthodes, `soi`, instanciation |
| **Tableaux** | Déclaration, accès aux éléments, types génériques `tableau(type)` |
| **Listes** | Création, ajout, suppression, itération |
| **Dictionnaires** | Littéraux `{}`, accès `.cle()`, `.valeur()`, types, itération sur valeurs |
| **Entrées/Sorties** | `affiche()`, `saisie()`, `saisie_nombre()` |
| **Exemples commentés** | Programmes complets avec explications ligne par ligne |
| **Erreurs courantes** | Messages d'erreur fréquents, causes et solutions |
| **FAQ** | Questions fréquentes des utilisateurs |

---

### 1.2 Documentation développeur (Compilateur)

Destinée aux contributeurs qui développent Lopos.

| Page | Contenu |
|------|---------|
| **Architecture générale** | Vue d'ensemble du pipeline : Lexer → Parseur → Générateur C |
| **Analyseur lexical** | Tokens, gestion de l'indentation (`DebutBloc`/`FinBloc`), regex |
| **Analyseur syntaxique** | Construction de l'AST, règles grammaticales |
| **Arbre syntaxique (AST)** | Types de nœuds, représentations internes |
| **Générateur de code C** | Traduction AST → C, conventions d'appel, gestion mémoire |
| **Gestion des types** | Distinction types primitifs vs classes, inférence de type |
| **CLI** | Arguments, options, gestion des erreurs |
| **Tests** | Structure des tests, comment ajouter un test |
| **Conventions de code** | Style Rust à respecter, naming, commentaires |

---

### 1.3 Documentation projet

| Page | Contenu |
|------|---------|
| **À propos** | License, contributeurs, lien vers le dépôt |
| **Roadmap** | Fonctionnalités futures, version actuelle |
| **Contribution** | Comment contribuer, guidelines de soumission |

---

## 2. Structure des pages

Chaque page de documentation devrait suivre ce modèle :

```markdown
# Titre de la page

## Introduction
Court paragraphe expliquant le sujet (2-3 phrases).

## Contenu principal
### Sous-section 1
Explication + exemple de code Lopos + résultat attendu.

### Sous-section 2
...

## Cas limites / Notes importantes
Informations sur les comportements edge case.

## Voir aussi
Liens vers les pages liées.
```

---

## 3. Conventions de rédaction

### 3.1 Code Lopos
- Utiliser des fences avec `lopos` comme langage : ````lopos
var x = 5
````
- Les exemples doivent être complets et exécutables
- Toujours montrer le résultat attendu

### 3.2 Code C (généré)
- Utiliser des fences avec `c` : ````c
int main() { ... }
````
- Expliquer les correspondances Lopos → C

### 3.3 Terminologie

| Terme anglais | Terme français à utiliser |
|---------------|--------------------------|
| Lexer | Analyseur lexical |
| Parser | Analyseur syntaxique |
| AST | Arbre syntaxique |
| Token | Jeton |
| Primitive type | Type primitif |
| Field | Champ |
| Instance | Instance / Objet |

---

## 4. Sources existantes à integrator

### Fichiers Markdown du projet `lps_code` :

| Fichier | Contenu à récup��rer |
|---------|---------------------|
| `README.md` | Installation, syntaxe de base, exemples |
| `CONTEXTE.md` | Architecture, pipeline, notes techniques |
| `OBJECTIF_FINAL.md` | Exemples détaillés, cas d'usage |
| `AGENTS.md` | Conventions de développement |

### Fichiers de test `.lps` :

| Fichier | Utilité |
|---------|---------|
| `demo.lps` | Exemple complet |
| `test_rpg_classe.lps` | Logique de jeu RPG |
| `t1.lps` | Tests d'appels de fonctions |

---

## 5. Hiérarchie des URLs (Django)

```
/docs/                           → Page d'accueil
/docs/langage/                   → Index catégorie Langage
/docs/langage/introduction/      → Introduction
/docs/langage/syntaxe/            → Syntaxe de base
/docs/langage/classes/           → Classes et objets
/docs/langage/fonctions/         → Fonctions
/docs/langage/tableaux/         → Tableaux
/docs/langage/entrees-sorties/     → Entrees/Sorties
/docs/langage/exemples/          → Exemples commentés
/docs/langage/erreurs/           → Erreurs courantes

/docs/developpement/            → Index catégorie Developpement
/docs/developpement/architecture/ → Architecture du compilateur
/docs/developpement/lexer/       → Analyseur lexical
/docs/developpement/parser/         → Analyseur syntaxique
/docs/developpement/generateur/   → Generateur C
/docs/developpement/types/        → Gestion des types

/docs/a-propos/                  → A propos du projet
/docs/roadmap/                  → Roadmap et fonctionnalites futures
```

---

## 6. Modeles de donnees (Django)

Proposition de structure pour la base de donnees :

```python
class Category(models.Model):
    name = models.CharField(max_length=100)
    slug = models.SlugField(unique=True)
    description = models.TextField(blank=True)
    order = models.PositiveIntegerField(default=0)
    icon = models.CharField(max_length=50, blank=True)

class Page(models.Model):
    category = models.ForeignKey(Category, on_delete=models.CASCADE)
    title = models.CharField(max_length=200)
    slug = models.SlugField()
    content = MarkdownField()
    content_html = models.TextField(blank=True)
    order = models.PositiveIntegerField(default=0)
    is_published = models.BooleanField(default=False)
    created_at = models.DateTimeField(auto_now_add=True)
    updated_at = models.DateTimeField(auto_now=True)

class CodeExample(models.Model):
    page = models.ForeignKey(Page, on_delete=models.CASCADE, related_name='examples')
    title = models.CharField(max_length=200)
    code_lopos = models.TextField()
    code_c_generated = models.TextField(blank=True)
    description = models.TextField(blank=True)
    expected_output = models.TextField(blank=True)
    order = models.PositiveIntegerField(default=0)
```

---

## 7. Checklist de redaction

### Phase 1 : Fondations
- [ ] Creer les categories dans Django Admin
- [ ] Importer/adapter le contenu existant (README.md, CONTEXTE.md)

### Commandes CLI
- `lopos -c <fichier.lps>` — Compile en executable
- `lopos -e <fichier.lps>` — Compile et execute
- `lopos --init <nom-projet>` — Initialise un nouveau projet (dossier, `.lps`, Makefile)
- `lopos --aide` — Affiche l'aide
- `lopos --version` — Affiche la version

### Comportements réels à documenter (limites actuelles)
- **Imports** : `import (module)`, `dans (module) import (sym1, sym2)`, `dans "mon fichier" importer _all` et `dans "mon fichier" importer "sym1, sym2"` ; résolution relative au fichier source (`.lps` implicite, `../` et sous-dossiers), modules déjà vus ignorés (cycles tolérés), erreur si un symbole demandé est introuvable, fusion plate sans détection de collision, classes et fonctions uniquement.
- **Dictionnaires** : clés textuelles ; type de valeur inféré de la première paire (`int` par défaut si vide) et suivi par variable ; `.cle("k")` lit/écrit, `.valeur()` retourne une liste typée.
- **Erreurs** : les erreurs lexicales, syntaxiques et sémantiques utilisent le format `Erreur à la ligne X, colonne Y : message`. Les erreurs du générateur C et de la résolution d'imports restent des messages textuels sans position source.
- **Syntaxe** : commentaires `#` UTF-8, opérateurs composés (`+=`, `-=`, `*=`, `/=`, `%=`), `non` / `!`, `retour()` et `tab()` ; les mots-clés (`tab`, `vide`, `non`, ...) ne peuvent pas être utilisés comme noms de variables.
- **Makefile de `--init`** : `FICHIER` liste les points d'entrée (`principal()`), `MODULES` les fichiers `.lps` importés (dépendances) ; `build_c` / `build_asm` utilisent `&& rm -f` pour ne pas supprimer les fichiers générés en cas d'échec.
- **ASM multiplateforme** : `--cible linux`, `--cible macos` ou `--cible windows` sélectionne le format et le runtime x86-64. Sans cible, l'OS hôte est utilisé ; en compilation croisée, un objet est produit et doit être lié sur l'OS cible. Sous Windows, les programmes ordinaires utilisent `lld-link` puis le fallback MinGW avec `gcc` et `libkernel32.a`; seul `principal(argc, argv)` utilise le CRT via Clang/GCC.
- **Tests** : `cargo test` couvre le pipeline, imports, dictionnaires, listes, arguments de fonction, diagnostics positionnés et `--init` ; `exemples/` fournit 17 programmes vérifiés en parité C/ASM ; voir `PLAN.md` pour la roadmap.

### Phase 2 : Documentation langage
- [ ] Introduction
- [ ] Installation
- [ ] Types primitifs
- [ ] Variables et operateurs
- [ ] Conditions
- [ ] Boucles
- [ ] Fonctions
- [ ] Classes
- [ ] Tableaux
- [ ] Entrees/Sorties
- [ ] Exemples commentés
- [ ] Erreurs courantes

### Phase 3 : Documentation developpement
- [ ] Architecture
- [ ] Lexer
- [ ] Parseur
- [ ] Generateur C
- [ ] Conventions de code

### Phase 4 : Finalisation
- [ ] Mise en page et navigation
- [ ] Recherche
- [ ] Verification des liens

---

## 8. Ressources externes

- Documentation Django : https://docs.djangoproject.com/
- django-markdownx : https://github.com/zyga/django-markdownx
- mkdocs-material : https://squidfunk.github.io/mkdocs-material/

---

*Derniere mise a jour : 2026-04-19*
