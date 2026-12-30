# Exemples de référence — Phase 0

Ces fichiers sont les exemples minimaux et exécutables de la Phase 0. Ils
servent à vérifier la syntaxe de base, l'analyse sémantique et la parité entre
les backends C et ASM.

## Compilation

Depuis la racine du dépôt :

```bash
for f in exemples/phase0/*.lps; do
    lopos --compile-c "$f"
    lopos --compile-asm "$f"
done
```

Un programme Lopos possède normalement une fonction `principal()` :

```lopos
fonc principal():
    affiche("Bonjour Lopos")
```

Les blocs sont délimités par l'indentation. Les commentaires commencent par
`#`, les chaînes utilisent des guillemets doubles et les types explicites sont
écrits entre parenthèses.

## Fichiers

- `01_socle.lps` : variables, types et opérations ;
- `02_fonctions.lps` : paramètres, retour et condition ;
- `03_collections.lps` : tableau, liste et dictionnaire ;
- `04_classes.lps` : classe, champ et méthode ;
- `05_types_option_resultat.lps` : déclaration des contrats `option` et
  `resultat` introduits par la Phase 1, avec `option_vide`, `option_valeur`,
  `succes`, `echec`, `option_est_present`, `resultat_est_succes` et les
  fonctions `*_lire_entier`.
- `06_propagation_resultat.lps` : propagation explicite avec
  `propager(resultat)`.
- `07_reference_faible.lps` : annotation `faible(Type)` et construction
  `faible_ref(objet)` pour casser les cycles de références.
- `08_arc_parametres.lps` : passage d'un handle ARC en paramètre et retour d'un
  résultat.
