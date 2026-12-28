mod analyse_semantique;
mod analyseur_lexical;
mod analyseur_syntaxique;
mod arbre_syntaxique;
mod generateur;
mod generateur_asm;
mod generateur_c;

use analyseur_lexical::AnalyseurLexical;
use analyseur_syntaxique::AnalyseurSyntaxique;
use arbre_syntaxique::Programme;
use generateur::Generateur;
use generateur_asm::GenerateurAsm;
use generateur_c::GenerateurC;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Backend {
    C,
    Asm,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
    Aide,
    Version,
    Init(String),
    Compiler {
        backend: Backend,
        executer: bool,
        fichier: String,
    },
}

fn analyser_args(args: &[String]) -> Result<Action, String> {
    if args.len() < 2 {
        return Ok(Action::Aide);
    }
    match args[1].as_str() {
        "--aide" | "-h" | "--help" => return Ok(Action::Aide),
        "--version" | "-v" => return Ok(Action::Version),
        "--init" => {
            if args.len() < 3 {
                return Err(
                    "Erreur : aucun nom de projet specifie\nUtilisation : lopos --init <nom-projet>"
                        .to_string(),
                );
            }
            return Ok(Action::Init(args[2].clone()));
        }
        _ => {}
    }

    let mut backend: Option<Backend> = None;
    let mut executer = false;
    let mut fichiers: Vec<String> = Vec::new();

    for arg in &args[1..] {
        match arg.as_str() {
            "--compile" | "--compile-c" | "-c" => {
                if backend.is_some() && backend != Some(Backend::C) {
                    return Err("Erreur : --compile-c et --compile-asm sont incompatibles".to_string());
                }
                backend = Some(Backend::C);
            }
            "--compile-asm" => {
                if backend.is_some() && backend != Some(Backend::Asm) {
                    return Err("Erreur : --compile-c et --compile-asm sont incompatibles".to_string());
                }
                backend = Some(Backend::Asm);
            }
            "--executer" | "-e" | "--run" | "-r" => executer = true,
            "--aide" | "-h" | "--help" => return Ok(Action::Aide),
            "--version" | "-v" => return Ok(Action::Version),
            autre if autre.starts_with('-') => {
                return Err(format!("Option inconnue : {}", autre));
            }
            autre => fichiers.push(autre.to_string()),
        }
    }

    if fichiers.len() != 1 {
        return Err(
            "Erreur : exactement un fichier .lps doit etre specifie\nUtilisation : lopos [--compile-c | --compile-asm] [-e] <fichier.lps>"
                .to_string(),
        );
    }

    Ok(Action::Compiler {
        backend: backend.unwrap_or(Backend::C),
        executer,
        fichier: fichiers.remove(0),
    })
}

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    match analyser_args(&args)? {
        Action::Aide => {
            afficher_aide();
            Ok(())
        }
        Action::Version => {
            afficher_version();
            Ok(())
        }
        Action::Init(nom) => init_projet(&nom),
        Action::Compiler {
            backend,
            executer,
            fichier,
        } => compiler(&fichier, backend, executer),
    }
}

fn compiler(fichier: &str, backend: Backend, executer: bool) -> Result<(), String> {
    if !fichier.ends_with(".lps") {
        return Err("Erreur : le fichier doit avoir l'extension .lps".to_string());
    }

    let source = fs::read_to_string(fichier).map_err(|e| {
        format!(
            "Erreur : impossible de lire le fichier '{}': {}",
            fichier, e
        )
    })?;

    let mut lexer = AnalyseurLexical::nouveau(&source);
    let jetons = lexer.analyser()?;

    let mut parser = AnalyseurSyntaxique::nouveau(jetons);
    let mut programme = parser.analyser()?;

    let dossier = Path::new(fichier)
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| ".".to_string());
    let mut modules_resolus = HashSet::new();
    resoudre_imports(&mut programme, &dossier, &mut modules_resolus)?;

    let mut generateur: Box<dyn Generateur> = match backend {
        Backend::C => Box::new(GenerateurC::nouveau()),
        Backend::Asm => Box::new(GenerateurAsm::nouveau()),
    };
    let code = generateur.generer(&programme)?;

    let nom_base = fichier.trim_end_matches(".lps");
    let fichier_exec = nom_base;

    match backend {
        Backend::C => {
            let fichier_c = format!("{}.c", nom_base);
            fs::write(&fichier_c, &code)
                .map_err(|e| format!("Erreur : impossible d'ecrire le fichier C: {}", e))?;
            println!("Code C genere : {}", fichier_c);
            let statut = Command::new("gcc")
                .args([&fichier_c, "-o", fichier_exec])
                .output()
                .map_err(|e| format!("Erreur : gcc n'est pas installe ou inaccessible: {}", e))?;
            if !statut.status.success() {
                let erreur = String::from_utf8_lossy(&statut.stderr);
                return Err(format!("Erreur de compilation C:\n{}", erreur));
            }
        }
        Backend::Asm => {
            let fichier_s = format!("{}.s", nom_base);
            let fichier_o = format!("{}.o", nom_base);
            fs::write(&fichier_s, &code)
                .map_err(|e| format!("Erreur : impossible d'ecrire le fichier ASM: {}", e))?;
            println!("Code ASM genere : {}", fichier_s);
            let statut_as = Command::new("as")
                .args([&fichier_s, "-o", &fichier_o])
                .output()
                .map_err(|e| format!("Erreur : as n'est pas installe ou inaccessible: {}", e))?;
            if !statut_as.status.success() {
                let erreur = String::from_utf8_lossy(&statut_as.stderr);
                return Err(format!("Erreur d'assemblage ASM:\n{}", erreur));
            }
            let statut_ld = Command::new("ld")
                .args([&fichier_o, "-o", fichier_exec])
                .output()
                .map_err(|e| format!("Erreur : ld n'est pas installe ou inaccessible: {}", e))?;
            if !statut_ld.status.success() {
                let erreur = String::from_utf8_lossy(&statut_ld.stderr);
                return Err(format!("Erreur d'edition de liens ASM:\n{}", erreur));
            }
        }
    }

    println!("Compilation reussie : {}", fichier_exec);

    if executer {
        println!("--- Execution ---");
        let chemin_exec = if fichier_exec.contains('/') {
            fichier_exec.to_string()
        } else {
            format!("./{}", fichier_exec)
        };
        let sortie = Command::new(chemin_exec)
            .output()
            .map_err(|e| format!("Erreur : impossible d'executer le programme: {}", e))?;

        print!("{}", String::from_utf8_lossy(&sortie.stdout));
        if !sortie.stderr.is_empty() {
            eprint!("{}", String::from_utf8_lossy(&sortie.stderr));
        }
    }

    Ok(())
}

fn resoudre_imports(
    programme: &mut Programme,
    dossier: &str,
    deja_vu: &mut HashSet<String>,
) -> Result<(), String> {
    let imports = std::mem::take(&mut programme.imports);

    for import in imports {
        let fichier_module = Path::new(dossier)
            .join(&import.module)
            .with_extension("lps")
            .to_string_lossy()
            .to_string();

        let chemin_canonical = Path::new(&fichier_module)
            .canonicalize()
            .map_err(|e| {
                format!(
                    "Erreur : module '{}' introuvable (cherche: {}): {}",
                    import.module, fichier_module, e
                )
            })?;
        let chemin_str = chemin_canonical.to_string_lossy().to_string();

        if deja_vu.contains(&chemin_str) {
            continue;
        }
        deja_vu.insert(chemin_str);

        let source = fs::read_to_string(&fichier_module).map_err(|e| {
            format!(
                "Erreur : impossible de lire le module '{}': {}",
                import.module, e
            )
        })?;

        let mut lexer = AnalyseurLexical::nouveau(&source);
        let jetons = lexer.analyser()?;
        let mut parser = AnalyseurSyntaxique::nouveau(jetons);
        let mut module = parser.analyser()?;

        let module_dossier = Path::new(&fichier_module)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| ".".to_string());
        resoudre_imports(&mut module, &module_dossier, deja_vu)?;

        if import.symboles.is_empty() {
            programme.classes.extend(module.classes);
            programme.fonctions.extend(module.fonctions);
        } else {
            for symbole in &import.symboles {
                let mut trouve = false;
                if let Some(classe) = module.classes.iter().find(|c| c.nom == *symbole) {
                    programme.classes.push(classe.clone());
                    trouve = true;
                }
                if let Some(fonc) = module.fonctions.iter().find(|f| f.nom == *symbole) {
                    programme.fonctions.push(fonc.clone());
                    trouve = true;
                }
                if !trouve {
                    return Err(format!(
                        "Erreur : symbole '{}' introuvable dans le module '{}'",
                        symbole, import.module
                    ));
                }
            }
        }
    }

    Ok(())
}

fn afficher_aide() {
    println!("Lopos - Compilateur de langage de programmation");
    println!("");
    println!("Utilisation :");
    println!("  lopos --compile-c <fichier.lps>     Compile via le backend C (defaut, alias -c / --compile)");
    println!("  lopos --compile-asm <fichier.lps>   Compile via le backend ASM x86-64");
    println!("  lopos -e <fichier.lps>              Compile (C par defaut) et execute");
    println!("  lopos --compile-asm -e <fichier.lps> Compile en ASM et execute");
    println!("  lopos --init <nom-projet>           Initialise un nouveau projet Lopos");
    println!("  lopos --aide                        Affiche cette aide");
    println!("  lopos --version                     Affiche la version");
    println!("");
    println!("Exemples :");
    println!("  lopos mon_programme.lps");
    println!("  lopos --compile-asm mon_programme.lps");
    println!("  lopos -e mon_programme.lps");
}

fn init_projet(nom: &str) -> Result<(), String> {
    let stem = Path::new(nom)
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("Erreur : nom de projet invalide : '{}'", nom))?;

    fs::create_dir_all(nom)
        .map_err(|e| format!("Erreur : impossible de creer le dossier '{}': {}", nom, e))?;

    let contenu_lps = "fonc principal():\n    affiche(\"Hello World !!!\")\n";
    let fichier_lps = format!("{}/{}.lps", nom, stem);
    fs::write(&fichier_lps, contenu_lps)
        .map_err(|e| format!("Erreur : impossible d'ecrire '{}': {}", fichier_lps, e))?;

    let contenu_makefile = format!(
        "FICHIER := {stem} \\\n\nrun:\n\t@for f in $(FICHIER); do \\\n\t\tlopos -c $$f.lps; \\\n\t\trm -rf ./$$f.c; \\\n\tdone\n\nclear:\n\t@for f in $(FICHIER); do \\\n\t\trm -rf ./$$f; \\\n\tdone\n\ntest:\n\t@for f in $(FICHIER); do \\\n\t\t./$$f; \\\n\tdone\n",
        stem = stem
    );
    let fichier_makefile = format!("{}/Makefile", nom);
    fs::write(&fichier_makefile, contenu_makefile)
        .map_err(|e| format!("Erreur : impossible d'ecrire '{}': {}", fichier_makefile, e))?;

    println!("Projet '{}' initialise avec succes !", nom);
    println!("  {}/", nom);
    println!("  +-- {}.lps", nom);
    println!("  +-- Makefile");
    Ok(())
}

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn afficher_version() {
    println!("lopos {}", VERSION);
}

#[cfg(test)]
mod tests {
    use super::*;
    use arbre_syntaxique::{Import, Programme};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COMPTEUR_TEST: AtomicUsize = AtomicUsize::new(0);

    fn dossier_test(nom: &str) -> PathBuf {
        let id = COMPTEUR_TEST.fetch_add(1, Ordering::SeqCst);
        let chemin = env::temp_dir().join(format!(
            "lopos_test_{}_{}_{}",
            nom,
            std::process::id(),
            id
        ));
        let _ = fs::remove_dir_all(&chemin);
        fs::create_dir_all(&chemin).unwrap();
        chemin
    }

    fn programme_avec_imports(imports: Vec<Import>) -> Programme {
        Programme {
            imports,
            classes: Vec::new(),
            fonctions: Vec::new(),
        }
    }

    #[test]
    fn test_pipeline_complet() {
        let source = r#"
classe Compteur:
    valeur: (entier)

    fonc incrementer() -> (entier):
        soi.valeur = soi.valeur + 1
        retour soi.valeur

fonc principal():
    var c = Compteur { valeur: 0 }
    affiche(c.valeur)
"#;
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();
        let mut parser = AnalyseurSyntaxique::nouveau(jetons);
        let programme = parser.analyser().unwrap();

        assert_eq!(programme.classes.len(), 1);
        assert_eq!(programme.classes[0].nom, "Compteur");
        assert_eq!(programme.fonctions.len(), 1);
    }

    #[test]
    fn test_resoudre_imports_simple() {
        let dossier = dossier_test("import_simple");
        fs::write(
            dossier.join("mod_test.lps"),
            "fonc saluer():\n    affiche(\"salut\")\n",
        )
        .unwrap();

        let mut programme = programme_avec_imports(vec![Import {
            module: "mod_test".to_string(),
            symboles: Vec::new(),
        }]);
        let mut deja_vu = HashSet::new();
        resoudre_imports(&mut programme, dossier.to_str().unwrap(), &mut deja_vu).unwrap();

        assert_eq!(programme.fonctions.len(), 1);
        assert_eq!(programme.fonctions[0].nom, "saluer");
        fs::remove_dir_all(dossier).unwrap();
    }

    #[test]
    fn test_resoudre_imports_selectif() {
        let dossier = dossier_test("import_selectif");
        fs::write(
            dossier.join("mod_test.lps"),
            "classe Saluer:\n    fonc dire():\n        affiche(\"salut\")\n\nfonc helper():\n    affiche(1)\n",
        )
        .unwrap();

        let mut programme = programme_avec_imports(vec![Import {
            module: "mod_test".to_string(),
            symboles: vec!["Saluer".to_string()],
        }]);
        let mut deja_vu = HashSet::new();
        resoudre_imports(&mut programme, dossier.to_str().unwrap(), &mut deja_vu).unwrap();

        assert_eq!(programme.classes.len(), 1);
        assert_eq!(programme.classes[0].nom, "Saluer");
        assert!(programme.fonctions.is_empty());

        let mut manquant = programme_avec_imports(vec![Import {
            module: "mod_test".to_string(),
            symboles: vec!["Inexistant".to_string()],
        }]);
        let err = resoudre_imports(
            &mut manquant,
            dossier.to_str().unwrap(),
            &mut HashSet::new(),
        )
        .unwrap_err();
        assert!(err.contains("Inexistant"), "message: {}", err);
        fs::remove_dir_all(dossier).unwrap();
    }

    #[test]
    fn test_resoudre_imports_relatif_et_cycle() {
        let dossier = dossier_test("import_cycle");
        let sous = dossier.join("sous");
        fs::create_dir_all(&sous).unwrap();
        fs::write(
            dossier.join("a.lps"),
            "import (sous/b)\nfonc f_a():\n    affiche(1)\n",
        )
        .unwrap();
        fs::write(
            sous.join("b.lps"),
            "import (../a)\nfonc f_b():\n    affiche(2)\n",
        )
        .unwrap();

        let mut programme = programme_avec_imports(vec![Import {
            module: "a".to_string(),
            symboles: Vec::new(),
        }]);
        let mut deja_vu = HashSet::new();
        resoudre_imports(&mut programme, dossier.to_str().unwrap(), &mut deja_vu).unwrap();

        assert_eq!(programme.fonctions.len(), 2);
        fs::remove_dir_all(dossier).unwrap();
    }

    #[test]
    fn test_init_projet() {
        let base = dossier_test("init");
        let projet = base.join("mon_projet");
        init_projet(projet.to_str().unwrap()).unwrap();

        let lps = fs::read_to_string(projet.join("mon_projet.lps")).unwrap();
        let makefile = fs::read_to_string(projet.join("Makefile")).unwrap();
        assert!(lps.contains("fonc principal():"));
        assert!(lps.contains("Hello World !!!"));
        assert!(makefile.contains("FICHIER := mon_projet"));
        assert!(makefile.contains("run:"));
        assert!(makefile.contains("clear:"));
        assert!(makefile.contains("test:"));
        fs::remove_dir_all(base).unwrap();
    }
}
