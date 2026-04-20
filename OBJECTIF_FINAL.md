# Lopos — Démonstrations et exemples

Ce document présente des exemples concrets couvrant toutes les fonctionnalités du langage Lopos.

---

## 1. Variables et types de base

```
// Déclaration simple avec inférence de type
var x = 42              // entier
var pi = 3.14           // decimal
var message = "bonjour" // texte
var actif = vrai        // booleen

// Déclaration avec type explicite
var age: (entier) = 25
var prix: (decimal) = 9.99
var nom: (texte) = "Alice"

// Valeurs spéciales
var rien = nul          // valeur nulle
var est_vrai = vrai     // booleen vrai
var est_faux = faux     // booleen faux
```

---

## 2. Opérations arithmétiques

```
fonc operations():
    var a = 10
    var b = 3

    // Opérations de base
    var somme = a + b           // 13
    var difference = a - b      // 7
    var produit = a * b         // 30
    var quotient = a / b        // 3
    var reste = a % b           // 1

    // Opérations composées
    var resultat = (a + b) * 2 - a / b  // 25

    // Négation
    var negatif = -a            // -10
    
    // incrémention
    var v1 = somme += a
    var v2 = somme -= a
    var v3 = somme /= a
    var v4 = somme //= a
    var v5 = somme *= a
    var v6 = somme %= a

    affiche(somme)
    affiche(difference)
    affiche(produit)
    affiche(quotient)
    affiche(reste)
    affiche(resultat)
    affiche(negatif)
    affiche(v1)
    affiche(v2)
    affiche(v3)
    affiche(v4)
    affiche(v5)
    affiche(v6)

```

---

## 3. Opérations logiques et comparaisons

```
fonc logique():
    var x = 10
    var y = 20

    // Comparaisons (retournent un booleen)
    affiche(x == y)     // faux
    affiche(x != y)     // vrai
    affiche(x < y)      // vrai
    affiche(x > y)      // faux
    affiche(x <= 10)    // vrai
    affiche(x >= 15)    // faux

    // Opérateurs logiques
    affiche(vrai && vrai)   // vrai
    affiche(vrai && faux)   // faux
    affiche(vrai || faux)   // vrai
    affiche(faux || faux)   // faux
    affiche(!vrai)          // faux
    affiche(!faux)          // vrai

    // Combinaison de conditions
    si (x > 5 && x < 15):
        affiche("x est entre 5 et 15")

    si (x == 10 || y == 30):
        affiche("au moins une condition est vraie")
```

---

## 4. Conditions

### Si simple

```
fonc verifier_age(age: (entier)):
    si (age >= 18):
        affiche("majeur")
```

### Si / Sinon

```
fonc pair_ou_impair(n: (entier)):
    si (n % 2 == 0):
        affiche("pair")
    sinon:
        affiche("impair")
```

### Si / Sinon si / Sinon

```
fonc note_appreciation(note: (entier)):
    si (note >= 16):
        affiche("tres bien")
    sinon (note >= 14):
        affiche("bien")
    sinon (note >= 12):
        affiche("assez bien")
    sinon (note >= 10):
        affiche("passable")
    alors:
        affiche("recalé")
```

### Conditions imbriquées

```
fonc acces_vip(age: (entier), membre: (booleen)):
    si (age >= 18):
        si (membre):
            affiche("entree VIP gratuite")
        sinon:
            affiche("entree VIP payante")
    sinon:
        affiche("acces refuse")
```

---

## 5. Boucles

### Tant que

```
fonc compte_a_rebours():
    var n = 10
    tantque (n > 0):
        affiche(n)
        n = n - 1
    affiche("decolage !")

// Somme des nombres de 1 à 100
fonc somme_1_a_100():
    var total = 0
    var i = 1
    tantque (i <= 100):
        total = total + i
        i = i + 1
    affiche(total)  // 5050
```

### Pour

```
fonc table_multiplication(nombre: (entier)):
    pour (var i = 1; i <= 10; i = i + 1):
        affiche(nombre * i)

// Compter de 0 à 9
fonc compter():
    pour (var i = 0; i < 10; i = i + 1):
        affiche(i)

// Compter à rebours
fonc rebours():
    pour (var i = 10; i > 0; i = i - 1):
        affiche(i)
```

### Boucles imbriquées

```
fonc triangle_etoiles():
    pour (var i = 1; i <= 5; i = i + 1):
        pour (var j = 0; j < i; j = j + 1):
            affiche(j)
```

---

## 6. Fonctions

### Fonction simple sans retour

```
fonc dire_bonjour():
    affiche("bonjour !")

fonc afficher_carre(n: (entier)):
    affiche(n * n)
```

### Fonction avec retour

```
fonc additionner(a: (entier), b: (entier)) -> (entier):
    retour a + b

fonc est_pair(n: (entier)) -> (booleen):
    retour n % 2 == 0

fonc maximum(a: (entier), b: (entier)) -> (entier):
    si (a > b):
        retour a
    sinon:
        retour b
```

### Fonction avec plusieurs paramètres

```
fonc presenter(nom: (texte), age: (entier), ville: (texte)):
    affiche(nom)
    affiche(age)
    affiche(ville)

fonc calculer_prix(prix: (decimal), quantite: (entier), taxe: (decimal)) -> (decimal):
    var total = prix * quantite
    retour total * (1 + taxe)
```

### Récursion

```
// Factorielle : n! = n * (n-1) * ... * 1
fonc factorielle(n: (entier)) -> (entier):
    si (n <= 1):
        retour 1
    retour n * factorielle(n - 1)

// Suite de Fibonacci
fonc fibonacci(n: (entier)) -> (entier):
    si (n <= 0):
        retour 0
    si (n == 1):
        retour 1
    retour fibonacci(n - 1) + fibonacci(n - 2)
```

---

## 7. Classes et objets

### Classe simple

```
classe Point:
    x: (entier)
    y: (entier)

    fonc deplacer(nx: (entier), ny: (entier)):
        soi.x = nx
        soi.y = ny

    fonc distance_origine() -> (entier):
        // Approximation : |x| + |y|
        var d = soi.x + soi.y
        si (d < 0):
            retour -d
        retour d

fonc utiliser_point():
    var p = Point { x: 3, y: 4 }
    affiche(p.x)          // 3
    affiche(p.y)          // 4
    affiche(p.distance_origine())  // 7
    p.deplacer(10, 20)
    affiche(p.x)          // 10
```

### Classe avec plusieurs méthodes

```
classe Calculatrice:
    memoire: (entier)

    fonc ajouter(v: (entier)) -> (entier):
        soi.memoire = soi.memoire + v
        retour soi.memoire

    fonc soustraire(v: (entier)) -> (entier):
        soi.memoire = soi.memoire - v
        retour soi.memoire

    fonc multiplier(v: (entier)) -> (entier):
        soi.memoire = soi.memoire * v
        retour soi.memoire

    fonc reinitialiser():
        soi.memoire = 0

    fonc obtenir() -> (entier):
        retour soi.memoire
}

fonc tester_calculatrice():
    var calc = Calculatrice { memoire: 0 }

    calc.ajouter(10)       // memoire = 10
    calc.ajouter(5)        // memoire = 15
    calc.multiplier(2)     // memoire = 30
    calc.soustraire(8)     // memoire = 22
    affiche(calc.obtenir())  // 22
    calc.reinitialiser()
    affiche(calc.obtenir())  // 0
```

### Classe représentant une entité

```
classe Etudiant:
    nom: (texte)
    note_maths: (entier)
    note_francais: (entier)
    note_sciences: (entier)

    fonc moyenne() -> (entier):
        var total = soi.note_maths + soi.note_francais + soi.note_sciences
        retour total / 3

    fonc mention() -> (texte):
        var m = soi.moyenne()
        si (m >= 16):
            retour "tres bien"
        si (m >= 14):
            retour "bien"
        si (m >= 12):
            retour "assez bien"
        si (m >= 10):
            retour "passable"
        retour "recalé"

    fonc est_admis() -> (booleen):
        retour soi.moyenne() >= 10
}

fonc bulletin_scolaire():
    var e = Etudiant {
        nom: "Marie",
        note_maths: 15,
        note_francais: 13,
        note_sciences: 17
    }

    affiche(e.nom)
    affiche(e.moyenne())    // 15
    affiche(e.mention())    // bien
    affiche(e.est_admis())  // vrai
}
```

---

## 8. Exemples avancés

### Compteur avec état

```
classe Compteur:
    valeur: (entier)
    pas: (entier)

    fonc incrementer() -> (entier):
        soi.valeur = soi.valeur + soi.pas
        retour soi.valeur

    fonc decrementer() -> (entier):
        soi.valeur = soi.valeur - soi.pas
        retour soi.valeur

    fonc reinitialiser():
        soi.valeur = 0

fonc tester_compteur():
    var c = Compteur { valeur: 0, pas: 5 }

    c.incrementer()   // 5
    c.incrementer()   // 10
    c.incrementer()   // 15
    c.decrementer()   // 10
    affiche(c.valeur)
```

### Minuteur / Chronomètre

```
classe Minuteur:
    secondes: (entier)
    en_marche: (booleen)

    fonc demarrer():
        soi.en_marche = vrai

    fonc arreter():
        soi.en_marche = faux

    fonc tic():
        si (soi.en_marche):
            soi.secondes = soi.secondes + 1
            
    fonc minutes() -> (entier):
        retour soi.secondes / 60

    fonc secondes_restantes() -> (entier):
        retour soi.secondes % 60

    fonc reinitialiser():
        soi.secondes = 0
        soi.en_marche = faux
```

### Pile (Stack) simplifiée

```
classe Pile:
    elements: (entier)
    taille: (entier)
    capacite: (entier)

    fonc empiler(valeur: (entier)):
        si (soi.taille < soi.capacite):
            soi.elements = soi.elements + valeur
            soi.taille = soi.taille + 1

    fonc est_vide() -> (booleen):
        retour soi.taille == 0

    fonc est_pleine() -> (booleen):
        retour soi.taille == soi.capacite

    fonc taille_actuelle() -> (entier):
        retour soi.taille
```

### Jeu de devinette

```
fonc jeu_devinette(secret: (entier)):
    var essais = 0
    var proposition = 0
    var gagne = faux

    // Simulation de tentative
    pour (var i = 1; i <= 10; i = i + 1):
        essais = i
        si (i == secret):
            gagne = vrai
            i = 11  // sortir de la boucle
        sinon (i < secret):
            affiche("plus grand")
        alors:
            affiche("plus petit")

    si (gagne):
        affiche("gagne en")
        affiche(essais)
        affiche("essais")
    sinon:
        affiche("perdu")
```

### Conversion de températures

```
classe ConvertisseurTemperature:
    fonc celsius_vers_fahrenheit(c: (entier)) -> (entier):
        retour c * 9 / 5 + 32

    fonc fahrenheit_vers_celsius(f: (entier)) -> (entier):
        retour (f - 32) * 5 / 9

    fonc afficher_table():
        pour (var c = 0; c <= 100; c = c + 10):
            var f = soi.celsius_vers_fahrenheit(c)
            affiche(c)
            affiche(f)
```

### Géométrie

```
classe Rectangle:
    largeur: (entier)
    hauteur: (entier)

    fonc surface() -> (entier):
        retour soi.largeur * soi.hauteur

    fonc perimetre() -> (entier):
        retour 2 * (soi.largeur + soi.hauteur)

    fonc est_carre() -> (booleen):
        retour soi.largeur == soi.hauteur

classe Cercle:
    rayon: (entier)

    fonc surface() -> (entier):
        // Approximation avec pi ≈ 3
        retour 3 * soi.rayon * soi.rayon

    fonc perimetre() -> (entier):
        retour 2 * 3 * soi.rayon

fonc tester_geometrie():
    var rect = Rectangle { largeur: 5, hauteur: 3 }
    affiche(rect.surface())     // 15
    affiche(rect.perimetre())   // 16
    affiche(rect.est_carre())   // faux

    var cercle = Cercle { rayon: 7 }
    affiche(cercle.surface())   // 147
    affiche(cercle.perimetre()) // 42
```

### Gestionnaire de score

```
classe Joueur:
    nom: (texte)
    score: (entier)
    vies: (entier)

    fonc gagner_points(pts: (entier)):
        soi.score = soi.score + pts

    fonc perdre_vie():
        soi.vies = soi.vies - 1

    fonc est_en_vie() -> (booleen):
        retour soi.vies > 0

    fonc niveau() -> (entier):
        retour soi.score / 100

fonc partie():
    var j = Joueur { nom: "Hero", score: 0, vies: 3 }

    j.gagner_points(50)
    j.gagner_points(75)
    affiche(j.score)      // 125
    affiche(j.niveau())   // 1

    j.perdre_vie()
    affiche(j.vies)       // 2
    affiche(j.est_en_vie())  // vrai
```

---

## 9. Programme principal complet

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

fonc factorielle(n: (entier)) -> (entier):
    si (n <= 1):
        retour 1
    retour n * factorielle(n - 1)

fonc est_premier(n: (entier)) -> (booleen):
    si (n < 2):
        retour faux
    pour (var i = 2; i * i <= n; i = i + 1):
        si (n % i == 0):
            retour faux
    retour vrai

fonc principal():
    // Test du compteur
    var c = Compteur { valeur: 0 }
    c.incrementer()
    c.incrementer()
    c.incrementer()
    affiche(c.valeur)

    // Test fibonacci
    affiche(fibonacci(10))

    // Test factorielle
    affiche(factorielle(6))

    // Test nombres premiers
    pour (var i = 1; i <= 20; i = i + 1):
        si (est_premier(i)):
            affiche(i)
```

## 10. input
```
var choix = saisie("Que Faire ? ")
```

## 11 .utilisation de clsse avancer
```
classe Perso:
    nom: (texte)
    pv: (entier)
    att: (entier)

    fonc recevoir_degat(val: (entier)) -> (entier):
        soi.pv = soi.pv - val
        affiche(soi.nom+" a perdu "+val+" PV")
        retour 0

    fonc attaque(cible: (Perso)) -> (entier):
        affiche(soi.nom+" attaque "+cible.nom)
        retour 0

fonc principal():
    var hero = Perso { nom: "Polo", pv: 5, att: 2 }
    var gluant = Perso { nom: "Gluant", pv: 3, att: 1 }
    var tour = 0
    var running = vrai
    tantque (running est vrai):
        tour = tour + 1
        affiche("----"+tour+"----")
        var choix = saisie_nombre("1 att ou 2 def 3 fuire?") 

        si (choix == 1):
            hero.attaque(gluant)
        sinon (choix == 2):
            affiche("rien")
        sinon (choix == 3):
            affiche(hero.nom+" prend la fuite !!!")
            quitter
        alors:
            affiche("mauvaise touche")
            quitter
        si (gluant.pv <= 0):
            affiche("g KO")
            running = faux
            quitter
        gluant.attaque(hero)
        si (hero.pv <= 0):
            affiche("h KO")
            running = faux
            quitter
```

---

## Compilation et exécution

```bash
# 1. Générer le code C
cargo run --release > programme.c

# 2. Compiler avec GCC
gcc programme.c -o programme

# 3. Exécuter
./programme
```

---

## Résumé des mots-clés

| Mot-clé   | Usage                           |
|-----------|---------------------------------|
| `classe`  | Définir une classe              |
| `fonc`    | Définir une fonction ou méthode |
| `var`     | Déclarer une variable           |
| `si`      | Condition                       |
| `sinon`   | Branche alternative             |
| `alors`   | Fin De Condition                |
| `tantque` | Boucle tant que                 |
| `pour`    | Boucle pour                     |
| `retour`  | Retourner une valeur            |
| `soi`     | Référence à l'objet courant     |
| `affiche` | Afficher une valeur             |
| `entier`  | Type entier                     |
| `decimal` | Type décimal                    |
| `texte`   | Type chaîne                     |
| `booleen` | Type booléen                    |
| `vide`    | Type vide                       |
| `vrai`    | Valeur vraie                    |
| `faux`    | Valeur fausse                   |
| `nulle`   | Valeur nulle                    |
| `saisie`  | Saisie clavier Utilisateur      |
