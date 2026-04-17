mod analyseur_lexical;
mod analyseur_syntaxique;
mod arbre_syntaxique;
mod generateur_c;

use analyseur_lexical::AnalyseurLexical;
use analyseur_syntaxique::AnalyseurSyntaxique;
use generateur_c::GenerateurC;
use std::env;
use std::fs;
use std::process::Command;

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        afficher_aide();
        return Ok(());
    }

    match args[1].as_str() {
        "--compile" | "-c" => {
            if args.len() < 3 {
                return Err(
                    "Erreur : aucun fichier specifie\nUtilisation : lopos --compile <fichier.lps>"
                        .to_string(),
                );
            }
            compiler(&args[2], false)
        }
        "--executer" | "-e" | "--run" | "-r" => {
            if args.len() < 3 {
                return Err(
                    "Erreur : aucun fichier specifie\nUtilisation : lopos --executer <fichier.lps>"
                        .to_string(),
                );
            }
            compiler(&args[2], true)
        }
        "--aide" | "-h" | "--help" => {
            afficher_aide();
            Ok(())
        }
        "--version" | "-v" => {
            afficher_version();
            Ok(())
        }
        _ => Err(format!(
            "Commande inconnue : {}\nUtilisez 'lopos --aide' pour l'aide ou 'lopos --version' pour la version",
            args[1]
        )),
    }
}

fn compiler(fichier: &str, executer: bool) -> Result<(), String> {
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
    let programme = parser.analyser()?;

    let mut generateur = GenerateurC::nouveau();
    let code_c = generateur.generer(&programme)?;

    let nom_base = fichier.trim_end_matches(".lps");
    let fichier_c = format!("{}.c", nom_base);
    let fichier_exec = nom_base;

    fs::write(&fichier_c, &code_c)
        .map_err(|e| format!("Erreur : impossible d'ecrire le fichier C: {}", e))?;

    println!("Code C genere : {}", fichier_c);

    let statut = Command::new("gcc")
        .args(&[&fichier_c, "-o", fichier_exec])
        .output()
        .map_err(|e| format!("Erreur : gcc n'est pas installe ou inaccessible: {}", e))?;

    if !statut.status.success() {
        let erreur = String::from_utf8_lossy(&statut.stderr);
        return Err(format!("Erreur de compilation C:\n{}", erreur));
    }

    println!("Compilation reussie : {}", fichier_exec);

    if executer {
        println!("--- Execution ---");
        let sortie = Command::new(format!("./{}", fichier_exec))
            .output()
            .map_err(|e| format!("Erreur : impossible d'executer le programme: {}", e))?;

        print!("{}", String::from_utf8_lossy(&sortie.stdout));
        if !sortie.stderr.is_empty() {
            eprint!("{}", String::from_utf8_lossy(&sortie.stderr));
        }
    }

    Ok(())
}

fn afficher_aide() {
    println!("Lopos - Compilateur de langage de programmation");
    println!("");
    println!("Utilisation :");
    println!("  lopos --compile <fichier.lps>    Compile un fichier .lps en executable");
    println!("  lopos --executer <fichier.lps>   Compile et execute un fichier .lps");
    println!("  lopos --aide                     Affiche cette aide");
    println!("  lopos --version                  Affiche la version");
    println!("");
    println!("Exemples :");
    println!("  lopos --compile mon_programme.lps");
    println!("  lopos --executer mon_programme.lps");
}

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn afficher_version() {
    println!("lopos {}", VERSION);
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
