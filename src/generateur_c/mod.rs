use crate::arbre_syntaxique::*;
use std::collections::HashMap;
use std::fmt::Write;

pub struct GenerateurC {
    sortie: String,
    indent: usize,
    types_vars: HashMap<String, String>,
}

impl GenerateurC {
    pub fn nouveau() -> Self {
        Self {
            sortie: String::new(),
            indent: 0,
            types_vars: HashMap::new(),
        }
    }

    pub fn generer(&mut self, programme: &Programme) -> Result<String, String> {
        self.sortie.clear();
        self.indent = 0;
        self.types_vars.clear();

        self.construire_env(programme);

        self.ligne("#include <stdio.h>");
        self.ligne("#include <stdlib.h>");
        self.ligne("#include <string.h>");
        self.ligne("");

        for classe in &programme.classes {
            self.generer_struct_classe(classe)?;
        }

        for classe in &programme.classes {
            self.generer_methodes_classe(classe)?;
        }

        for fonction in &programme.fonctions {
            let nom_c = if fonction.nom == "principal" {
                "main"
            } else {
                &fonction.nom
            };
            self.generer_fonction(fonction, nom_c)?;
        }

        Ok(self.sortie.clone())
    }

    fn construire_env(&mut self, programme: &Programme) {
        for classe in &programme.classes {
            for methode in &classe.methodes {
                for inst in &methode.corps {
                    self.collecter_types_inst(inst);
                }
            }
        }
        for fonction in &programme.fonctions {
            for (nom, type_) in &fonction.parametres {
                self.types_vars.insert(nom.clone(), type_vers_c(type_));
            }
            for inst in &fonction.corps {
                self.collecter_types_inst(inst);
            }
        }
    }

    fn collecter_types_inst(&mut self, inst: &Instruction) {
        match inst {
            Instruction::Var { nom, type_, valeur } => {
                let type_c = match type_ {
                    Some(t) => type_vers_c(t),
                    None => inferer_type_c(valeur),
                };
                self.types_vars.insert(nom.clone(), type_c);
            }
            Instruction::Si {
                branche_alors,
                branches_sinon,
                branche_alors_defaut,
                ..
            } => {
                for i in branche_alors {
                    self.collecter_types_inst(i);
                }
                for (_, corps) in branches_sinon {
                    for i in corps {
                        self.collecter_types_inst(i);
                    }
                }
                if let Some(corps) = branche_alors_defaut {
                    for i in corps {
                        self.collecter_types_inst(i);
                    }
                }
            }
            Instruction::TantQue { corps, .. } | Instruction::Pour { corps, .. } => {
                for i in corps {
                    self.collecter_types_inst(i);
                }
            }
            _ => {}
        }
    }

    fn generer_struct_classe(&mut self, classe: &Classe) -> Result<(), String> {
        self.ligne(&format!("typedef struct {} {{", classe.nom));
        self.indent += 1;
        for champ in &classe.champs {
            let type_c = type_vers_c(&champ.type_);
            self.ligne(&format!("{} {};", type_c, champ.nom));
        }
        self.indent -= 1;
        self.ligne(format!("}} {};", classe.nom));
        self.ligne("");
        Ok(())
    }

    fn generer_methodes_classe(&mut self, classe: &Classe) -> Result<(), String> {
        for methode in &classe.methodes {
            let type_retour_c = type_vers_c(&methode.type_retour);
            let mut params = format!("{}* soi", classe.nom);
            for (nom, type_) in &methode.parametres {
                let type_c = type_vers_c(type_);
                params.push_str(&format!(", {} {}", type_c, nom));
            }

            let nom_complet = format!("{}_{}", classe.nom, methode.nom);
            self.ligne(&format!("{} {}({}) {{", type_retour_c, nom_complet, params));
            self.indent += 1;

            for instruction in &methode.corps {
                self.generer_instruction(instruction, Some(classe))?;
            }

            self.indent -= 1;
            self.ligne("}");
            self.ligne("");
        }
        Ok(())
    }

    fn generer_fonction(&mut self, fonction: &Fonction, nom_c: &str) -> Result<(), String> {
        let type_retour_c = type_vers_c(&fonction.type_retour);
        let mut params = String::new();
        for (i, (nom, type_)) in fonction.parametres.iter().enumerate() {
            if i > 0 {
                params.push_str(", ");
            }
            let type_c = type_vers_c(type_);
            params.push_str(&format!("{} {}", type_c, nom));
        }

        self.ligne(&format!("{} {}({}) {{", type_retour_c, nom_c, params));
        self.indent += 1;

        for instruction in &fonction.corps {
            self.generer_instruction(instruction, None)?;
        }

        self.indent -= 1;
        self.ligne("}");
        self.ligne("");
        Ok(())
    }

    fn generer_instruction(
        &mut self,
        instruction: &Instruction,
        classe_courante: Option<&Classe>,
    ) -> Result<(), String> {
        match instruction {
            Instruction::Var { nom, type_, valeur } => {
                let type_c = match type_ {
                    Some(t) => type_vers_c(t),
                    None => inferer_type_c(valeur),
                };
                let expr = self.generer_expression(valeur, classe_courante)?;
                self.ligne(&format!("{} {} = {};", type_c, nom, expr));
            }
            Instruction::Affectation { cible, valeur } => {
                let cible_str = self.generer_expression(cible, classe_courante)?;
                let valeur_str = self.generer_expression(valeur, classe_courante)?;
                self.ligne(&format!("{} = {};", cible_str, valeur_str));
            }
            Instruction::Retour(expr) => {
                let expr_str = self.generer_expression(expr, classe_courante)?;
                self.ligne(&format!("return {};", expr_str));
            }
            Instruction::Expression(expr) => {
                let expr_str = self.generer_expression(expr, classe_courante)?;
                self.ligne(&format!("{};", expr_str));
            }
            Instruction::Si {
                condition,
                branche_alors,
                branches_sinon,
                branche_alors_defaut,
            } => {
                let cond_str = self.generer_expression(condition, classe_courante)?;
                self.ligne(&format!("if ({}) {{", cond_str));
                self.indent += 1;
                for inst in branche_alors {
                    self.generer_instruction(inst, classe_courante)?;
                }
                self.indent -= 1;

                for (cond, corps) in branches_sinon {
                    let c_str = self.generer_expression(cond, classe_courante)?;
                    self.ligne(&format!("}} else if ({}) {{", c_str));
                    self.indent += 1;
                    for inst in corps {
                        self.generer_instruction(inst, classe_courante)?;
                    }
                    self.indent -= 1;
                }

                if let Some(defaut) = branche_alors_defaut {
                    self.ligne("} else {");
                    self.indent += 1;
                    for inst in defaut {
                        self.generer_instruction(inst, classe_courante)?;
                    }
                    self.indent -= 1;
                }
                self.ligne("}");
            }
            Instruction::TantQue { condition, corps } => {
                let cond_str = self.generer_expression(condition, classe_courante)?;
                self.ligne(&format!("while ({}) {{", cond_str));
                self.indent += 1;
                for inst in corps {
                    self.generer_instruction(inst, classe_courante)?;
                }
                self.indent -= 1;
                self.ligne("}");
            }
            Instruction::Pour {
                init,
                condition,
                mise_a_jour,
                corps,
            } => {
                let init_str = self.generer_instruction_pour_init(init, classe_courante)?;
                let cond_str = self.generer_expression(condition, classe_courante)?;
                let maj_str = self.generer_instruction_pour_init(mise_a_jour, classe_courante)?;
                self.ligne(&format!("for ({}; {}; {}) {{", init_str, cond_str, maj_str));
                self.indent += 1;
                for inst in corps {
                    self.generer_instruction(inst, classe_courante)?;
                }
                self.indent -= 1;
                self.ligne("}");
            }
            Instruction::Affiche(expr) => {
                let expr_str = self.generer_expression(expr, classe_courante)?;
                let type_expr = inferer_type_c(expr);
                let format_spec = match type_expr.as_str() {
                    "int" => "%d",
                    "double" => "%f",
                    "char*" => "%s",
                    _ => "%d",
                };
                self.ligne(&format!("printf(\"{}\\n\", {});", format_spec, expr_str));
            }
            Instruction::Saisie { nom, type_, prompt } => {
                let type_c = match type_ {
                    Some(t) => type_vers_c(t),
                    None => "int".to_string(),
                };
                let format_spec = match type_ {
                    Some(t) => match t {
                        Type::Entier => "%d",
                        Type::Decimal => "%lf",
                        Type::Texte => "%s",
                        _ => "%d",
                    },
                    None => "%d",
                };
                self.ligne(&format!("{} {};", type_c, nom));
                self.ligne(&format!("printf(\"{}\\n\", \"{}: \");", "%s", prompt));
                if format_spec == "%s" {
                    self.ligne(&format!("scanf(\"{}\", {});", format_spec, nom));
                } else {
                    self.ligne(&format!("scanf(\"{}\", &{});", format_spec, nom));
                }
            }
        }
        Ok(())
    }

    fn generer_instruction_pour_init(
        &mut self,
        instruction: &Instruction,
        classe_courante: Option<&Classe>,
    ) -> Result<String, String> {
        match instruction {
            Instruction::Var { nom, type_, valeur } => {
                let type_c = match type_ {
                    Some(t) => type_vers_c(t),
                    None => inferer_type_c(valeur),
                };
                let expr = self.generer_expression(valeur, classe_courante)?;
                Ok(format!("{} {} = {}", type_c, nom, expr))
            }
            Instruction::Affectation { cible, valeur } => {
                let cible_str = self.generer_expression(cible, classe_courante)?;
                let valeur_str = self.generer_expression(valeur, classe_courante)?;
                Ok(format!("{} = {}", cible_str, valeur_str))
            }
            _ => Ok(String::new()),
        }
    }

    fn generer_expression(
        &mut self,
        expr: &Expression,
        classe_courante: Option<&Classe>,
    ) -> Result<String, String> {
        match expr {
            Expression::LitEntier(v) => Ok(v.to_string()),
            Expression::LitDecimal(v) => Ok(v.to_string()),
            Expression::LitTexte(v) => Ok(format!("\"{}\"", v)),
            Expression::LitBooleen(v) => Ok(if *v { "1" } else { "0" }.to_string()),
            Expression::Nulle => Ok("NULL".to_string()),
            Expression::Ident(nom) => Ok(nom.clone()),
            Expression::Soi => Ok("(*soi)".to_string()),
            Expression::Binaire { gauche, op, droite } => {
                let g = self.generer_expression(gauche, classe_courante)?;
                let d = self.generer_expression(droite, classe_courante)?;
                let operateur = match op {
                    OperateurBinaire::Addition => "+",
                    OperateurBinaire::Soustraction => "-",
                    OperateurBinaire::Multiplication => "*",
                    OperateurBinaire::Division => "/",
                    OperateurBinaire::Modulo => "%",
                    OperateurBinaire::Egal => "==",
                    OperateurBinaire::Different => "!=",
                    OperateurBinaire::PlusPetit => "<",
                    OperateurBinaire::PlusGrand => ">",
                    OperateurBinaire::PlusPetitEgal => "<=",
                    OperateurBinaire::PlusGrandEgal => ">=",
                    OperateurBinaire::Et => "&&",
                    OperateurBinaire::Ou => "||",
                };
                Ok(format!("({} {} {})", g, operateur, d))
            }
            Expression::Unaie { op, operande } => {
                let o = self.generer_expression(operande, classe_courante)?;
                match op {
                    OperateurUnaie::Negation => Ok(format!("(-{})", o)),
                    OperateurUnaie::Non => Ok(format!("(!{})", o)),
                }
            }
            Expression::Appel { appele, arguments } => {
                let args_str: Vec<String> = arguments
                    .iter()
                    .map(|a| self.generer_expression(a, classe_courante))
                    .collect::<Result<Vec<_>, _>>()?;

                match appele.as_ref() {
                    Expression::AccesChamp { objet, champ } => {
                        let obj_str = self.generer_expression(objet, classe_courante)?;
                        let classe_obj =
                            inferer_classe_expr(objet, classe_courante, &self.types_vars)?;
                        let nom_complet = format!("{}_{}", classe_obj, champ);
                        let args = if args_str.is_empty() {
                            format!("&{}", obj_str)
                        } else {
                            format!("&{}, {}", obj_str, args_str.join(", "))
                        };
                        Ok(format!("{}({})", nom_complet, args))
                    }
                    Expression::Ident(nom) => Ok(format!("{}({})", nom, args_str.join(", "))),
                    _ => Err("Appel non supporte".to_string()),
                }
            }
            Expression::AccesChamp { objet, champ } => {
                let obj_str = self.generer_expression(objet, classe_courante)?;
                Ok(format!("{}.{}", obj_str, champ))
            }
            Expression::Nouveau { classe, champs } => {
                let mut init = format!("({}){{ ", classe);
                for (i, (nom, valeur)) in champs.iter().enumerate() {
                    if i > 0 {
                        init.push_str(", ");
                    }
                    let val_str = self.generer_expression(valeur, classe_courante)?;
                    init.push_str(&format!(".{} = {}", nom, val_str));
                }
                init.push_str(" }");
                Ok(init)
            }
        }
    }

    fn ligne(&mut self, texte: impl AsRef<str>) {
        let indent_str = "    ".repeat(self.indent);
        writeln!(self.sortie, "{}{}", indent_str, texte.as_ref()).unwrap();
    }
}

fn type_vers_c(type_: &Type) -> String {
    match type_ {
        Type::Entier => "int".to_string(),
        Type::Decimal => "double".to_string(),
        Type::Texte => "char*".to_string(),
        Type::Booleen => "int".to_string(),
        Type::Vide => "void".to_string(),
        Type::Classe(nom) => nom.clone(),
        Type::Tableau(_) => "void*".to_string(),
    }
}

fn inferer_type_c(expr: &Expression) -> String {
    match expr {
        Expression::LitEntier(_) => "int".to_string(),
        Expression::LitDecimal(_) => "double".to_string(),
        Expression::LitTexte(_) => "char*".to_string(),
        Expression::LitBooleen(_) => "int".to_string(),
        Expression::Nulle => "void*".to_string(),
        Expression::Binaire { op, gauche, droite } => match op {
            OperateurBinaire::Egal
            | OperateurBinaire::Different
            | OperateurBinaire::PlusPetit
            | OperateurBinaire::PlusGrand
            | OperateurBinaire::PlusPetitEgal
            | OperateurBinaire::PlusGrandEgal
            | OperateurBinaire::Et
            | OperateurBinaire::Ou => "int".to_string(),
            _ => {
                let type_g = inferer_type_c(gauche);
                if type_g == "double" || inferer_type_c(droite) == "double" {
                    "double".to_string()
                } else {
                    "int".to_string()
                }
            }
        },
        Expression::Unaie { op, .. } => match op {
            OperateurUnaie::Negation => "int".to_string(),
            OperateurUnaie::Non => "int".to_string(),
        },
        Expression::Nouveau { classe, .. } => classe.clone(),
        _ => "int".to_string(),
    }
}

fn inferer_classe_expr(
    expr: &Expression,
    classe_courante: Option<&Classe>,
    types_vars: &HashMap<String, String>,
) -> Result<String, String> {
    match expr {
        Expression::Ident(nom) => {
            if let Some(type_c) = types_vars.get(nom) {
                Ok(type_c.clone())
            } else {
                Err(format!("Variable '{}' inconnue", nom))
            }
        }
        Expression::Soi => {
            if let Some(c) = classe_courante {
                Ok(c.nom.clone())
            } else {
                Err("soi utilise hors classe".to_string())
            }
        }
        _ => Err("Impossible de determiner la classe".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyseur_lexical::AnalyseurLexical;
    use crate::analyseur_syntaxique::AnalyseurSyntaxique;

    fn compiler_source(source: &str) -> String {
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();
        let mut parser = AnalyseurSyntaxique::nouveau(jetons);
        let programme = parser.analyser().unwrap();

        let mut generateur = GenerateurC::nouveau();
        generateur.generer(&programme).unwrap()
    }

    #[test]
    fn test_generer_fonction_simple() {
        let source = "fonc principal():\n    var x = 5 + 3\n    affiche(x)\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("void main()"));
        assert!(code_c.contains("int x = (5 + 3);"));
        assert!(code_c.contains("printf(\"%d\\n\", x);"));
    }

    #[test]
    fn test_generer_classe() {
        let source = "classe Compteur:\n    valeur: (entier)\n\n    fonc incrementer() -> (entier):\n        retour soi.valeur + 1\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("typedef struct Compteur"));
        assert!(code_c.contains("int Compteur_incrementer(Compteur* soi)"));
    }

    #[test]
    fn test_generer_si_sinon() {
        let source = "fonc verifier():\n    var x = 10\n    si (x > 5):\n        affiche(1)\n    sinon:\n        affiche(0)\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("if ((x > 5))"));
        assert!(code_c.contains("} else {"));
    }

    #[test]
    fn test_generer_tant_que() {
        let source = "fonc boucler():\n    var i = 0\n    tantque (i < 10):\n        i = i + 1\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("while ((i < 10))"));
    }

    #[test]
    fn test_generer_pour() {
        let source =
            "fonc compter():\n    pour (var i = 0; i < 10; i = i + 1):\n        affiche(i)\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("for (int i = 0; (i < 10); i = (i + 1))"));
    }

    #[test]
    fn test_parametres_types() {
        let source = "fonc ajouter(a: (entier), b: (entier)) -> (entier):\n    retour a + b\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("int ajouter(int a, int b)"));
    }
}
