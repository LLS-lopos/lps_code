# Changelog

Toutes les modifications importantes de Lopos sont décrites dans ce fichier.

## [0.2.0] - 2026-12-30

### Ajouts

- Backend ASM x86-64 pour Linux, macOS et Windows.
- Option `--cible linux|macos|windows` pour choisir la plateforme ASM.
- Runtime natif adapté aux syscalls Linux, à `libSystem` macOS et à `kernel32` Windows.
- Fallback automatique MinGW (`gcc` + `libkernel32.a`) si `kernel32.lib` n'est pas disponible.
- Makefile généré avec `ASM_CIBLE`.
- Dossier `exemples/` couvrant les fonctionnalités principales et les imports.
- Documentation d'installation Linux, macOS, Windows et Git Bash.

### Corrections

- Paramètres texte générés correctement en `char*` côté C.
- Promotion automatique `entier` vers `decimal` dans les opérations mixtes ASM.
- Listes typées alignées entre les backends C et ASM.
- Support de `%=` et des expressions `retour()` / `tab()`.
- Commentaires UTF-8 pris en charge.
- Mot-clé `non` reconnu.
- Résolution des imports relatifs, des sous-dossiers et des noms contenant des espaces.
- Diagnostics sémantiques avec positions ligne/colonne et suivi correct des lignes
  vides et des commentaires dans l'analyseur lexical.

### Vérification

- `cargo build --release` validé.
- 71 tests Rust validés.
- 17 exemples vérifiés en parité C/ASM sous Linux.
- Génération d'objets Mach-O et COFF validée par compilation croisée.

## [0.1.x]

Versions précédentes du compilateur Lopos.
