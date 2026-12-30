mod analyse_semantique;
mod analyseur_lexical;
mod analyseur_syntaxique;
mod arbre_syntaxique;
mod generateur;
mod generateur_asm;
mod generateur_c;

use analyseur_lexical::AnalyseurLexical;
use analyseur_syntaxique::AnalyseurSyntaxique;
use arbre_syntaxique::{Import, Programme};
use generateur::Generateur;
use generateur_asm::{GenerateurAsm, Plateforme};
use generateur_c::GenerateurC;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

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
        cible: Plateforme,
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
    let mut cible = Plateforme::hote();
    let mut fichiers: Vec<String> = Vec::new();
    let mut i = 1;

    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--compile" | "--compile-c" | "--cc" | "-c" => {
                if backend.is_some() && backend != Some(Backend::C) {
                    return Err(
                        "Erreur : --compile-c (--cc) et --compile-asm (--casm) sont incompatibles"
                            .to_string(),
                    );
                }
                backend = Some(Backend::C);
            }
            "--compile-asm" | "--casm" => {
                if backend.is_some() && backend != Some(Backend::Asm) {
                    return Err(
                        "Erreur : --compile-c (--cc) et --compile-asm (--casm) sont incompatibles"
                            .to_string(),
                    );
                }
                backend = Some(Backend::Asm);
            }
            "--executer" | "-e" | "--run" | "-r" => executer = true,
            "--cible" | "--target" => {
                i += 1;
                let valeur = args
                    .get(i)
                    .ok_or_else(|| "Erreur : --cible necessite une valeur (linux, macos, windows)".to_string())?;
                cible = Plateforme::depuis_nom(valeur)?;
            }
            "--aide" | "-h" | "--help" => return Ok(Action::Aide),
            "--version" | "-v" => return Ok(Action::Version),
            autre if autre.starts_with("--cible=") || autre.starts_with("--target=") => {
                let valeur = autre.split('=').nth(1).unwrap_or("");
                cible = Plateforme::depuis_nom(valeur)?;
            }
            autre if autre.starts_with('-') => {
                return Err(format!("Option inconnue : {}", autre));
            }
            autre => fichiers.push(autre.to_string()),
        }
        i += 1;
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
        cible,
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
            cible,
        } => compiler(&fichier, backend, executer, cible),
    }
}

fn compiler(fichier: &str, backend: Backend, executer: bool, cible: Plateforme) -> Result<(), String> {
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
    let mut environnement = analyse_semantique::EnvironnementTypes::nouveau();
    environnement.valider_programme(&programme)?;

    let mut generateur: Box<dyn Generateur> = match backend {
        Backend::C => Box::new(GenerateurC::nouveau()),
        Backend::Asm => Box::new(GenerateurAsm::avec_plateforme(cible)),
    };
    let code = generateur.generer(&programme)?;

    let nom_base = fichier.trim_end_matches(".lps");
    let fichier_exec = if backend == Backend::Asm
        || (backend == Backend::C && Plateforme::hote() == Plateforme::Windows)
    {
        format!("{}{}", nom_base, cible.extension_executable())
    } else {
        nom_base.to_string()
    };

    match backend {
        Backend::C => {
            let fichier_c = format!("{}.c", nom_base);
            fs::write(&fichier_c, &code)
                .map_err(|e| format!("Erreur : impossible d'ecrire le fichier C: {}", e))?;
            println!("Code C genere : {}", fichier_c);
            let statut = Command::new("gcc")
                .args([&fichier_c, "-o", &fichier_exec])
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
            let principal_a_arguments = programme
                .fonctions
                .iter()
                .find(|fonction| fonction.nom == "principal")
                .map(|fonction| !fonction.parametres.is_empty())
                .unwrap_or(false);
            assembler_asm(
                &fichier_s,
                &fichier_o,
                &fichier_exec,
                cible,
                principal_a_arguments,
            )?;
            if executer && cible != Plateforme::hote() {
                return Err(format!(
                    "Erreur : execution impossible en compilation croisee vers '{}' (cible : {})",
                    cible.nom(),
                    fichier_o
                ));
            }
        }
    }

    println!("Compilation reussie : {}", fichier_exec);

    if executer {
        println!("--- Execution ---");
        let chemin_exec = if Path::new(&fichier_exec).is_absolute()
            || fichier_exec.contains('/')
            || fichier_exec.contains('\\')
        {
            fichier_exec.to_string()
        } else {
            format!("./{}", fichier_exec)
        };
        let enfant = Command::new(chemin_exec)
            .stdin(Stdio::inherit())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Erreur : impossible d'executer le programme: {}", e))?;
        let sortie = enfant
            .wait_with_output()
            .map_err(|e| format!("Erreur : impossible d'executer le programme: {}", e))?;

        print!("{}", String::from_utf8_lossy(&sortie.stdout));
        if !sortie.stderr.is_empty() {
            eprint!("{}", String::from_utf8_lossy(&sortie.stderr));
        }
    }

    Ok(())
}

fn executer_outil(commande: &str, args: &[&str], etape: &str) -> Result<(), String> {
    let sortie = Command::new(commande)
        .args(args)
        .output()
        .map_err(|e| format!("Erreur : {} n'est pas installe ou inaccessible: {}", commande, e))?;
    if !sortie.status.success() {
        return Err(format!(
            "Erreur {} :\n{}",
            etape,
            String::from_utf8_lossy(&sortie.stderr)
        ));
    }
    Ok(())
}

fn assembler_asm(
    fichier_s: &str,
    fichier_o: &str,
    fichier_exec: &str,
    cible: Plateforme,
    principal_a_arguments: bool,
) -> Result<(), String> {
    let hote = Plateforme::hote();
    let base = fichier_s.trim_end_matches(".s");
    match (cible, hote) {
        (Plateforme::Linux, Plateforme::Linux) => {
            executer_outil("as", &[fichier_s, "-o", fichier_o], "d'assemblage ASM")?;
            executer_outil(
                "ld",
                &[fichier_o, "-o", fichier_exec],
                "d'edition de liens ASM",
            )
        }
        (Plateforme::Linux, _) => {
            executer_outil(
                "clang",
                &[
                    "-target",
                    "x86_64-unknown-linux-gnu",
                    "-c",
                    fichier_s,
                    "-o",
                    fichier_o,
                ],
                "d'assemblage ASM croise (Linux)",
            )?;
            println!(
                "Objet ELF genere : {} (edition de liens sur Linux : as {}.s -o {}.o && ld {}.o -o {})",
                fichier_o, base, base, base, base
            );
            Ok(())
        }
        (Plateforme::Macos, Plateforme::Macos) => executer_outil(
            "clang",
            &["-arch", "x86_64", fichier_s, "-o", fichier_exec],
            "d'assemblage/edition de liens ASM (macOS)",
        ),
        (Plateforme::Macos, _) => {
            executer_outil(
                "clang",
                &[
                    "-target",
                    "x86_64-apple-darwin",
                    "-c",
                    fichier_s,
                    "-o",
                    fichier_o,
                ],
                "d'assemblage ASM croise (macOS)",
            )?;
            println!(
                "Objet Mach-O genere : {} (edition de liens sur macOS : clang -arch x86_64 {}.s -o {})",
                fichier_o, base, fichier_exec
            );
            Ok(())
        }
        (Plateforme::Windows, Plateforme::Windows) => {
            executer_outil(
                "clang",
                &["-c", fichier_s, "-o", fichier_o],
                "d'assemblage ASM (Windows)",
            )?;
            if principal_a_arguments {
                // Le CRT Windows appelle `main(argc, argv)`.
                let sortie_clang = Command::new("clang")
                    .args([fichier_o, "-o", fichier_exec])
                    .output();
                if sortie_clang
                    .as_ref()
                    .map(|sortie| sortie.status.success())
                    .unwrap_or(false)
                {
                    Ok(())
                } else {
                    let sortie_gcc = Command::new("gcc")
                        .args([fichier_o, "-o", fichier_exec])
                        .output()
                        .map_err(|e| {
                            format!(
                                "Erreur : ni clang ni gcc MinGW ne sont accessibles: {}",
                                e
                            )
                        })?;
                    if sortie_gcc.status.success() {
                        Ok(())
                    } else {
                        let erreur_clang = match &sortie_clang {
                            Ok(sortie) => String::from_utf8_lossy(&sortie.stderr).to_string(),
                            Err(erreur) => erreur.to_string(),
                        };
                        Err(format!(
                            "Erreur d'edition de liens ASM (Windows). clang: {}\
                             \nFallback MinGW gcc: {}",
                            erreur_clang,
                            String::from_utf8_lossy(&sortie_gcc.stderr)
                        ))
                    }
                }
            } else {
                // Les programmes Lopos sans argc/argv utilisent un point
                // d'entrée direct et n'ont pas besoin du CRT Windows.
                let sortie_lld = Command::new("lld-link")
                    .args([
                        "/subsystem:console",
                        "/machine:x64",
                        "/entry:main",
                        &format!("/out:{}", fichier_exec),
                        fichier_o,
                    ])
                    .output()
                    .ok();
                if sortie_lld
                    .as_ref()
                    .map(|sortie| sortie.status.success())
                    .unwrap_or(false)
                {
                    Ok(())
                } else {
                    let sortie_gcc = Command::new("gcc")
                        .args([
                            "-nostdlib",
                            fichier_o,
                            "-o",
                            fichier_exec,
                            "-Wl,--entry=main",
                            "-lkernel32",
                        ])
                        .output()
                        .map_err(|e| {
                            format!("Erreur : gcc MinGW est inaccessible: {}", e)
                        })?;
                    if sortie_gcc.status.success() {
                        Ok(())
                    } else {
                        let erreur_lld = sortie_lld
                            .map(|sortie| String::from_utf8_lossy(&sortie.stderr).to_string())
                            .unwrap_or_else(|| "lld-link inaccessible".to_string());
                        Err(format!(
                            "Erreur d'edition de liens ASM (Windows). lld-link: {}\
                             \nFallback MinGW gcc: {}",
                            erreur_lld,
                            String::from_utf8_lossy(&sortie_gcc.stderr)
                        ))
                    }
                }
            }
        }
        (Plateforme::Windows, _) => {
            executer_outil(
                "clang",
                &[
                    "-target",
                    "x86_64-windows-gnu",
                    "-c",
                    fichier_s,
                    "-o",
                    fichier_o,
                ],
                "d'assemblage ASM croise (Windows)",
            )?;
            println!(
                "Objet COFF genere : {} (edition de liens sur Windows : clang -c {}.s -o {}.o && lld-link /entry:main /out:{} {}.o)",
                fichier_o, base, base, fichier_exec, base
            );
            Ok(())
        }
    }
}

fn chemin_module(dossier: &str, module: &str) -> String {
    let chemin = Path::new(dossier).join(module);
    if module.ends_with(".lps") {
        chemin.to_string_lossy().to_string()
    } else {
        format!("{}.lps", chemin.to_string_lossy())
    }
}

fn ajouter_classe(programme: &mut Programme, classe: arbre_syntaxique::Classe) {
    if !programme.classes.iter().any(|c| c.nom == classe.nom) {
        programme.classes.push(classe);
    }
}

fn ajouter_fonction(programme: &mut Programme, fonction: arbre_syntaxique::Fonction) {
    if !programme.fonctions.iter().any(|f| f.nom == fonction.nom) {
        programme.fonctions.push(fonction);
    }
}

fn charger_module(
    import: &Import,
    dossier: &str,
    deja_vu: &mut HashSet<String>,
    cache: &mut HashMap<String, Programme>,
) -> Result<String, String> {
    let fichier_module = chemin_module(dossier, &import.module);
    let chemin_canonical = Path::new(&fichier_module).canonicalize().map_err(|e| {
        format!(
            "Erreur : module '{}' introuvable (cherche: {}): {}",
            import.module, fichier_module, e
        )
    })?;
    let cle = chemin_canonical.to_string_lossy().to_string();

    deja_vu.insert(cle.clone());

    if !cache.contains_key(&cle) {
        let source = fs::read_to_string(&fichier_module).map_err(|e| {
            format!(
                "Erreur : impossible de lire le module '{}': {}",
                import.module, e
            )
        })?;

        let mut lexer = AnalyseurLexical::nouveau(&source);
        let jetons = lexer.analyser()?;
        let mut parser = AnalyseurSyntaxique::nouveau(jetons);
        let module = parser.analyser()?;
        cache.insert(cle.clone(), module);

        let module_dossier = Path::new(&fichier_module)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| ".".to_string());
        let mut module_resolu = cache.get(&cle).unwrap().clone();
        resoudre_imports_avec_cache(&mut module_resolu, &module_dossier, deja_vu, cache)?;
        cache.insert(cle.clone(), module_resolu);
    }

    Ok(cle)
}

fn resoudre_imports_avec_cache(
    programme: &mut Programme,
    dossier: &str,
    deja_vu: &mut HashSet<String>,
    cache: &mut HashMap<String, Programme>,
) -> Result<(), String> {
    let imports = std::mem::take(&mut programme.imports);

    for import in imports {
        let cle = charger_module(&import, dossier, deja_vu, cache)?;
        let module = cache.get(&cle).unwrap();

        if import.symboles.is_empty() {
            for classe in &module.classes {
                ajouter_classe(programme, classe.clone());
            }
            for fonction in &module.fonctions {
                ajouter_fonction(programme, fonction.clone());
            }
        } else {
            for symbole in &import.symboles {
                let mut trouve = false;
                if let Some(classe) = module.classes.iter().find(|c| c.nom == *symbole) {
                    ajouter_classe(programme, classe.clone());
                    trouve = true;
                }
                if let Some(fonc) = module.fonctions.iter().find(|f| f.nom == *symbole) {
                    ajouter_fonction(programme, fonc.clone());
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

fn resoudre_imports(
    programme: &mut Programme,
    dossier: &str,
    deja_vu: &mut HashSet<String>,
) -> Result<(), String> {
    let mut cache = HashMap::new();
    resoudre_imports_avec_cache(programme, dossier, deja_vu, &mut cache)
}

fn afficher_aide() {
    println!("Lopos - Compilateur de langage de programmation");
    println!("");
    println!("Utilisation :");
    println!("  lopos --compile-c <fichier.lps>     Compile via le backend C (defaut, alias --cc / -c / --compile)");
    println!("  lopos --compile-asm <fichier.lps>   Compile via le backend ASM x86-64 (alias --casm)");
    println!("  lopos --cible linux|macos|windows   Choix de l'OS cible du backend ASM (par defaut : OS hote)");
    println!("  lopos -e <fichier.lps>              Compile (C par defaut) et execute");
    println!("  lopos --compile-asm -e <fichier.lps> Compile en ASM et execute");
    println!("  lopos --init <nom-projet>           Initialise un nouveau projet Lopos");
    println!("  lopos --aide                        Affiche cette aide");
    println!("  lopos --version                     Affiche la version");
    println!("");
    println!("Exemples :");
    println!("  lopos mon_programme.lps");
    println!("  lopos --compile-asm mon_programme.lps");
    println!("  lopos --compile-asm --cible macos mon_programme.lps");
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
        "# FICHIER = points d'entree (contiennent principal), pas les modules importes.\n\
FICHIER := {stem}\n\
# MODULES = fichiers .lps importes (dependances de recompilation uniquement).\n\
MODULES :=\n\
# ASM_CIBLE peut valoir linux, macos ou windows (vide = OS hote).\n\
ASM_CIBLE ?=\n\
\n\
build_c: $(MODULES)\n\
\t@for f in $(FICHIER); do \\\n\
\t\tlopos -c $$f.lps && rm -f ./$$f.c; \\\n\
\tdone\n\
\n\
build_asm: $(MODULES)\n\
\t@for f in $(FICHIER); do \\\n\
\t\tlopos --compile-asm $(if $(ASM_CIBLE),--cible $(ASM_CIBLE),) $$f.lps && rm -f ./$$f.o ./$$f.s; \\\n\
\tdone\n\
\n\
clear:\n\
\t@for f in $(FICHIER); do \\\n\
\t\trm -f ./$$f; \\\n\
\tdone\n\
\n\
run:\n\
\t@for f in $(FICHIER); do \\\n\
\t\t./$$f; \\\n\
\tdone\n",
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
    use std::io::Write;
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
    fn test_exemples_phase0_valides() {
        let fichiers = [
            "exemples/phase0/01_socle.lps",
            "exemples/phase0/02_fonctions.lps",
            "exemples/phase0/03_collections.lps",
            "exemples/phase0/04_classes.lps",
            "exemples/phase0/05_types_option_resultat.lps",
            "exemples/phase0/06_propagation_resultat.lps",
            "exemples/phase0/07_reference_faible.lps",
            "exemples/phase0/08_arc_parametres.lps",
        ];

        for fichier in fichiers {
            let source = fs::read_to_string(fichier).unwrap();
            let mut lexer = AnalyseurLexical::nouveau(&source);
            let jetons = lexer.analyser().unwrap();
            let mut parser = AnalyseurSyntaxique::nouveau(jetons);
            let programme = parser
                .analyser()
                .unwrap_or_else(|erreur| panic!("{}: {}", fichier, erreur));
            let mut environnement = analyse_semantique::EnvironnementTypes::nouveau();
            environnement.valider_programme(&programme).unwrap();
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
    fn test_resoudre_imports_mot_cle_importer() {
        let dossier = dossier_test("import_importer");
        fs::write(
            dossier.join("mon fichier.lps"),
            "fonc ma_fonction_1():\n    affiche(1)\n\nfonc ma_fonction_2():\n    affiche(2)\n\nclasse Saluer:\n    fonc dire():\n        affiche(\"salut\")\n",
        )
        .unwrap();

        let source_all = "dans \"mon fichier\" importer _all\n";
        let mut lexer = AnalyseurLexical::nouveau(source_all);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let mut prog = parser.analyser().unwrap();
        resoudre_imports(&mut prog, dossier.to_str().unwrap(), &mut HashSet::new()).unwrap();
        assert_eq!(prog.fonctions.len(), 2);
        assert_eq!(prog.classes.len(), 1);

        let source_sel = "dans \"mon fichier\" importer \"ma_fonction_1, ma_fonction_2\"\n";
        let mut lexer = AnalyseurLexical::nouveau(source_sel);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let mut prog = parser.analyser().unwrap();
        resoudre_imports(&mut prog, dossier.to_str().unwrap(), &mut HashSet::new()).unwrap();
        assert_eq!(prog.fonctions.len(), 2);
        assert!(prog.classes.is_empty());

        let source_err = "dans \"mon fichier\" importer \"inexistant\"\n";
        let mut lexer = AnalyseurLexical::nouveau(source_err);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let mut prog = parser.analyser().unwrap();
        let err = resoudre_imports(&mut prog, dossier.to_str().unwrap(), &mut HashSet::new())
            .unwrap_err();
        assert!(err.contains("inexistant"), "message: {}", err);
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
    fn test_resoudre_imports_importer_chemins_et_cycles() {
        let dossier = dossier_test("import_chemins");
        let sous = dossier.join("sous");
        fs::create_dir_all(&sous).unwrap();
        fs::write(
            sous.join("mon fichier.lps"),
            "dans \"../racine\" importer \"f_racine\"\nfonc f1():\n    affiche(1)\n\nfonc f2():\n    affiche(2)\n",
        )
        .unwrap();
        fs::write(
            dossier.join("racine.lps"),
            "dans \"sous/mon fichier\" importer \"f1\"\nfonc f_racine():\n    affiche(3)\n",
        )
        .unwrap();
        fs::write(sous.join("mon.fichier.lps"), "fonc f_point():\n    affiche(4)\n").unwrap();

        let mut prog = programme_avec_imports(vec![Import {
            module: "sous/mon fichier".to_string(),
            symboles: Vec::new(),
        }]);
        resoudre_imports(&mut prog, dossier.to_str().unwrap(), &mut HashSet::new()).unwrap();
        let mut noms: Vec<&str> = prog.fonctions.iter().map(|f| f.nom.as_str()).collect();
        noms.sort();
        assert_eq!(noms, vec!["f1", "f2", "f_racine"]);

        let mut prog_ext = programme_avec_imports(vec![Import {
            module: "sous/mon fichier.lps".to_string(),
            symboles: vec!["f1".to_string()],
        }]);
        resoudre_imports(&mut prog_ext, dossier.to_str().unwrap(), &mut HashSet::new()).unwrap();
        assert_eq!(prog_ext.fonctions.len(), 1);
        assert_eq!(prog_ext.fonctions[0].nom, "f1");

        let mut prog_point = programme_avec_imports(vec![Import {
            module: "sous/mon.fichier".to_string(),
            symboles: Vec::new(),
        }]);
        resoudre_imports(&mut prog_point, dossier.to_str().unwrap(), &mut HashSet::new()).unwrap();
        assert_eq!(prog_point.fonctions.len(), 1);
        assert_eq!(prog_point.fonctions[0].nom, "f_point");

        let mut prog_absent = programme_avec_imports(vec![Import {
            module: "sous/inexistant".to_string(),
            symboles: Vec::new(),
        }]);
        let err = resoudre_imports(
            &mut prog_absent,
            dossier.to_str().unwrap(),
            &mut HashSet::new(),
        )
        .unwrap_err();
        assert!(err.contains("introuvable"), "message: {}", err);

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
        assert!(makefile.contains("MODULES :="));
        assert!(makefile.contains("build_c: $(MODULES)"));
        assert!(makefile.contains("build_asm: $(MODULES)"));
        assert!(makefile.contains("lopos -c $$f.lps && rm -f ./$$f.c;"));
        assert!(makefile.contains(
            "lopos --compile-asm $(if $(ASM_CIBLE),--cible $(ASM_CIBLE),) $$f.lps && rm -f ./$$f.o ./$$f.s;"
        ));
        assert!(makefile.contains("clear:"));
        assert!(makefile.contains("run:"));
        assert!(!makefile.contains("rm -rf"));
        assert!(!makefile.contains("test:"));
        fs::remove_dir_all(base).unwrap();
    }

    fn args(parts: &[&str]) -> Vec<String> {
        std::iter::once("lopos")
            .chain(parts.iter().copied())
            .map(String::from)
            .collect()
    }

    #[test]
    fn test_cli_backend_par_defaut_et_alias() {
        let attendu = Action::Compiler {
            backend: Backend::C,
            executer: false,
            fichier: "prog.lps".to_string(),
            cible: Plateforme::hote(),
        };
        assert_eq!(analyser_args(&args(&[])).unwrap(), Action::Aide);
        assert_eq!(
            analyser_args(&args(&["prog.lps"])).unwrap(),
            attendu
        );
        assert_eq!(
            analyser_args(&args(&["-c", "prog.lps"])).unwrap(),
            attendu
        );
        assert_eq!(
            analyser_args(&args(&["--compile-c", "prog.lps"])).unwrap(),
            attendu
        );
        assert_eq!(
            analyser_args(&args(&["--compile", "prog.lps"])).unwrap(),
            attendu
        );
        assert_eq!(
            analyser_args(&args(&["--cc", "prog.lps"])).unwrap(),
            attendu
        );
    }

    #[test]
    fn test_cli_backend_asm_et_execution() {
        let asm = Action::Compiler {
            backend: Backend::Asm,
            executer: false,
            fichier: "prog.lps".to_string(),
            cible: Plateforme::hote(),
        };
        let asm_exec = Action::Compiler {
            backend: Backend::Asm,
            executer: true,
            fichier: "prog.lps".to_string(),
            cible: Plateforme::hote(),
        };
        let c_exec = Action::Compiler {
            backend: Backend::C,
            executer: true,
            fichier: "prog.lps".to_string(),
            cible: Plateforme::hote(),
        };
        assert_eq!(
            analyser_args(&args(&["--compile-asm", "prog.lps"])).unwrap(),
            asm
        );
        assert_eq!(analyser_args(&args(&["--casm", "prog.lps"])).unwrap(), asm);
        assert_eq!(
            analyser_args(&args(&["--casm", "-e", "prog.lps"])).unwrap(),
            asm_exec
        );
        assert_eq!(
            analyser_args(&args(&["--compile-asm", "-e", "prog.lps"])).unwrap(),
            asm_exec
        );
        assert_eq!(
            analyser_args(&args(&["-e", "--compile-asm", "prog.lps"])).unwrap(),
            asm_exec
        );
        assert_eq!(analyser_args(&args(&["-e", "prog.lps"])).unwrap(), c_exec);
    }

    #[test]
    fn test_cli_conflits_et_fichiers_manquants() {
        assert!(analyser_args(&args(&[
            "--compile-c",
            "--compile-asm",
            "prog.lps"
        ]))
        .unwrap_err()
        .contains("incompatibles"));
        assert!(analyser_args(&args(&["--compile-asm", "-c", "prog.lps"]))
            .unwrap_err()
            .contains("incompatibles"));
        assert!(analyser_args(&args(&["--cc", "--casm", "prog.lps"]))
            .unwrap_err()
            .contains("incompatibles"));
        assert!(analyser_args(&args(&["--compile-asm"]))
            .unwrap_err()
            .contains("exactement un fichier"));
        assert!(analyser_args(&args(&["a.lps", "b.lps"]))
            .unwrap_err()
            .contains("exactement un fichier"));
        assert!(analyser_args(&args(&["--inconnu", "prog.lps"]))
            .unwrap_err()
            .contains("Option inconnue"));
        assert!(analyser_args(&args(&["--init"]))
            .unwrap_err()
            .contains("nom de projet"));
        assert_eq!(
            analyser_args(&args(&["--version"])).unwrap(),
            Action::Version
        );
        assert_eq!(
            analyser_args(&args(&["--init", "demo_projet"])).unwrap(),
            Action::Init("demo_projet".to_string())
        );
        assert!(compiler("inexistant.lps", Backend::C, false, Plateforme::hote())
            .unwrap_err()
            .contains("impossible de lire"));
    }

    fn compiler_et_executer(source: &str, nom: &str, backend: Backend, entree: &str) -> (String, i32) {
        let dossier = dossier_test(nom);
        let fichier = dossier.join(format!("{}.lps", nom));
        fs::write(&fichier, source).unwrap();
        compiler(fichier.to_str().unwrap(), backend, false, Plateforme::hote()).unwrap();
        let executable = if cfg!(windows) {
            dossier.join(format!("{}.exe", nom))
        } else {
            dossier.join(nom)
        };
        let mut enfant = Command::new(&executable)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        enfant
            .stdin
            .take()
            .unwrap()
            .write_all(entree.as_bytes())
            .unwrap();
        let sortie = enfant.wait_with_output().unwrap();
        let code = sortie.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&sortie.stdout).to_string();
        fs::remove_dir_all(dossier).unwrap();
        (stdout, code)
    }

    fn normaliser_pointeurs(sortie: &str) -> Vec<String> {
        sortie
            .lines()
            .map(|ligne| {
                let octets = ligne.as_bytes();
                if octets.len() == 1 && (octets[0] < 32 || octets[0] == b'*') {
                    "<ptr>".to_string()
                } else {
                    ligne.to_string()
                }
            })
            .collect()
    }

    fn normaliser_fins_de_ligne(sortie: &str) -> String {
        sortie.replace("\r\n", "\n")
    }

    fn verifier_parite(source: &str, nom: &str, entree: &str, normaliser: bool) {
        let (sortie_c, code_c) = compiler_et_executer(source, nom, Backend::C, entree);
        let (sortie_asm, code_asm) = compiler_et_executer(source, nom, Backend::Asm, entree);
        assert_eq!(code_c, code_asm, "code de retour pour {}", nom);
        let sortie_c = normaliser_fins_de_ligne(&sortie_c);
        let sortie_asm = normaliser_fins_de_ligne(&sortie_asm);
        if normaliser {
            assert_eq!(
                normaliser_pointeurs(&sortie_c),
                normaliser_pointeurs(&sortie_asm),
                "stdout pour {}",
                nom
            );
        } else {
            assert_eq!(sortie_c, sortie_asm, "stdout pour {}", nom);
        }
    }

    #[test]
    fn test_differentiel_c_asm_exemples() {
        verifier_parite(include_str!("../demo.lps"), "demo", "test\n3.5\n", false);
        verifier_parite(include_str!("../t1.lps"), "t1", "", false);
        verifier_parite(
            include_str!("../test_rpg_classe.lps"),
            "test_rpg_classe",
            "",
            false,
        );
        verifier_parite(include_str!("../test_dict.lps"), "test_dict", "", false);
        verifier_parite(include_str!("../test_dict2.lps"), "test_dict2", "", false);
        verifier_parite(include_str!("../test_dict3.lps"), "test_dict3", "", false);
        verifier_parite(
            include_str!("../test_dict_valeur2.lps"),
            "test_dict_valeur2",
            "",
            false,
        );
        verifier_parite(
            include_str!("../test_dict_valeur.lps"),
            "test_dict_valeur",
            "",
            true,
        );
    }

    #[test]
    fn test_differentiel_c_asm_plus_de_six_arguments() {
        let source = r#"
fonc somme(a: (entier), b: (entier), c: (entier), d: (entier), e: (entier), f: (entier), g: (entier)) -> (entier):
    retour a + b + c + d + e + f + g

fonc principal():
    affiche(somme(1, 2, 3, 4, 5, 6, 7))
"#;
        verifier_parite(source, "plus_de_six_arguments", "", false);
    }

    #[test]
    fn test_differentiel_c_asm_option_resultat() {
        let source = r#"
fonc principal():
    var absent: (option(entier)) = nulle
    var present = option_valeur(42)
    var erreur = echec("probleme")
    var reussi = succes(42)
    affiche(option_est_present(absent))
    affiche(option_est_present(present))
    affiche(resultat_est_succes(erreur))
    affiche(resultat_est_succes(reussi))
    affiche(option_lire_entier(present))
    affiche(resultat_lire_entier(reussi))
"#;
        verifier_parite(source, "option_resultat", "", false);
    }

    #[test]
    fn test_differentiel_c_asm_propagation_resultat() {
        verifier_parite(
            include_str!("../exemples/phase0/06_propagation_resultat.lps"),
            "propagation_resultat",
            "",
            false,
        );
    }

    #[test]
    fn test_differentiel_c_asm_reference_faible() {
        verifier_parite(
            include_str!("../exemples/phase0/07_reference_faible.lps"),
            "reference_faible",
            "",
            false,
        );
    }

    #[test]
    fn test_differentiel_c_asm_arc_parametres() {
        verifier_parite(
            include_str!("../exemples/phase0/08_arc_parametres.lps"),
            "arc_parametres",
            "",
            false,
        );
    }

    #[test]
    fn test_differentiel_c_asm_argc_argv() {
        let source = r#"
fonc principal(argc: (entier), argv: (tableau(texte))):
    affiche(argc)
"#;
        verifier_parite(source, "argc_argv", "", false);
    }

    #[test]
    fn test_differentiel_c_asm_parite_ast() {
        let source = r#"
classe Point:
    x: (entier)
    y: (entier)

    fonc somme() -> (entier):
        retour soi.x + soi.y

fonc factorielle(n: (entier)) -> (entier):
    si (n <= 1):
        retour 1
    retour n * factorielle(n - 1)

fonc principal():
    var p = Point { x: 3, y: 4 }
    affiche(p.somme())
    affiche(factorielle(5))
    var tabv = [10, 20, 30]
    tabv[1] = 25
    affiche(tabv[1])

    var x = 0
    tantque (x < 5):
        x += 1
        si (x != 3):
            affiche(x)

    pour i dans range(0, 10):
        si (i == 8):
            quitter
        affiche(i)

    var d = {"a": 1, "b": 2}
    d.cle("c") = 3
    affiche(d.cle("c"))

    var l = liste()
    ajoute(l, 7)
    ajoute(l, 8)
    pour v dans l:
        affiche(v)

    var txt = "total=" + x
    affiche(txt)
    var prix: (decimal) = 2.5
    affiche(prix + 1.25)
"#;
        verifier_parite(source, "ast_parite", "", false);
    }

    #[test]
    fn test_import_importer_compilation_c_asm() {
        let dossier = dossier_test("compil_importer");
        let sous = dossier.join("sous dos");
        fs::create_dir_all(&sous).unwrap();
        fs::write(
            sous.join("mon fichier.lps"),
            "classe Saluer:\n    fonc dire() -> (texte):\n        retour \"salut\"\n\nfonc ma_fonction_1() -> (entier):\n    retour 10\n\nfonc ma_fonction_2() -> (entier):\n    retour 20\n",
        )
        .unwrap();
        let source = r#"
dans "sous dos/mon fichier" importer _all
dans "sous dos/mon fichier" importer "ma_fonction_1"

fonc principal():
    affiche(ma_fonction_1())
    affiche(ma_fonction_2())
    var s = Saluer {}
    affiche(s.dire())
"#;
        let fichier = dossier.join("prog.lps");
        fs::write(&fichier, source).unwrap();
        compiler(fichier.to_str().unwrap(), Backend::C, false, Plateforme::hote()).unwrap();
        let sortie_c = Command::new(dossier.join("prog")).output().unwrap();
        assert!(sortie_c.status.success());
        compiler(fichier.to_str().unwrap(), Backend::Asm, false, Plateforme::hote()).unwrap();
        let sortie_asm = Command::new(dossier.join("prog")).output().unwrap();
        assert!(sortie_asm.status.success());
        let sortie_c = normaliser_fins_de_ligne(&String::from_utf8_lossy(&sortie_c.stdout));
        let sortie_asm = normaliser_fins_de_ligne(&String::from_utf8_lossy(&sortie_asm.stdout));
        assert_eq!(sortie_c, sortie_asm);
        let sortie = sortie_c;
        assert_eq!(sortie, "10\n20\nsalut\n");
        fs::remove_dir_all(dossier).unwrap();
    }
}
