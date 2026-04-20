use crate::arbre_syntaxique::{Type, *};
use std::collections::HashMap;
use std::fmt::Write;

pub struct GenerateurC {
    sortie: String,
    indent: usize,
    types_vars: HashMap<String, String>,
    types_params: HashMap<String, Type>,
    temp_count: usize,
    concat_instructions: Vec<String>,
}

impl GenerateurC {
    pub fn nouveau() -> Self {
        Self {
            sortie: String::new(),
            indent: 0,
            types_vars: HashMap::new(),
            types_params: HashMap::new(),
            temp_count: 0,
            concat_instructions: Vec::new(),
        }
    }

    pub fn generer(&mut self, programme: &Programme) -> Result<String, String> {
        self.sortie.clear();
        self.indent = 0;
        self.types_vars.clear();
        self.types_params.clear();
        self.temp_count = 0;
        self.concat_instructions.clear();

        self.construire_env(programme);

        self.ligne("#include <stdio.h>");
        self.ligne("#include <stdlib.h>");
        self.ligne("#include <string.h>");
        self.ligne("");

        for classe in &programme.classes {
            self.generer_struct_classe(classe)?;
        }

        for classe in &programme.classes {
            self.generer_signatures_methodes(classe)?;
        }

        for fonction in &programme.fonctions {
            let type_retour_c = type_vers_c(&fonction.type_retour);
            let mut params = String::new();
            for (i, (nom, type_)) in fonction.parametres.iter().enumerate() {
                if i > 0 {
                    params.push_str(", ");
                }
                let type_c = type_vers_c(type_);
                let type_non_pointeur = type_c.trim_end_matches('*');
                if type_c == "void" || type_c == "void*" {
                    params.push_str(&format!("void* {}", nom));
                } else if est_type_primitif(&type_c) {
                    params.push_str(&format!("{} {}", type_non_pointeur, nom));
                } else {
                    params.push_str(&format!("{}* {}", type_non_pointeur, nom));
                }
            }
            self.ligne(&format!(
                "{} {}({});",
                type_retour_c,
                if fonction.nom == "principal" {
                    "main"
                } else {
                    &fonction.nom
                },
                params
            ));
        }
        self.ligne("");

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
                self.types_vars
                    .insert("soi".to_string(), classe.nom.clone());
                self.types_params
                    .insert("soi".to_string(), Type::Classe(classe.nom.clone()));
                for (nom, type_) in &methode.parametres {
                    self.types_params.insert(nom.clone(), type_.clone());
                }
                for inst in &methode.corps {
                    self.collecter_types_inst(inst);
                }
            }
        }
        for fonction in &programme.fonctions {
            for (nom, type_) in &fonction.parametres {
                self.types_params.insert(nom.clone(), type_.clone());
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
                    None => {
                        if let Expression::Nouveau { classe, .. } = valeur {
                            classe.clone()
                        } else {
                            inferer_type_c(valeur)
                        }
                    }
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

    fn generer_signatures_methodes(&mut self, classe: &Classe) -> Result<(), String> {
        for methode in &classe.methodes {
            let type_retour_c = type_vers_c(&methode.type_retour);
            let mut params = format!("{}* soi", classe.nom);
            for (nom, type_) in &methode.parametres {
                let type_c = type_vers_c(type_);
                let type_non_pointeur = type_c.trim_end_matches('*');
                if type_c == "void" {
                    params.push_str(&format!(", void* {}", nom));
                } else if est_type_primitif(&type_c) {
                    params.push_str(&format!(", {} {}", type_non_pointeur, nom));
                } else {
                    params.push_str(&format!(", {}* {}", type_non_pointeur, nom));
                }
            }
            let nom_complet = format!("{}_{}", classe.nom, methode.nom);
            self.ligne(&format!("{} {}({});", type_retour_c, nom_complet, params));
        }
        self.ligne("");
        Ok(())
    }

    fn generer_methodes_classe(&mut self, classe: &Classe) -> Result<(), String> {
        for methode in &classe.methodes {
            let type_retour_c = type_vers_c(&methode.type_retour);
            let mut params = format!("{}* soi", classe.nom);
            for (nom, type_) in &methode.parametres {
                let type_c = type_vers_c(type_);
                let type_non_pointeur = type_c.trim_end_matches('*');
                if type_c == "void" {
                    params.push_str(&format!(", void* {}", nom));
                } else if est_type_primitif(&type_c) {
                    params.push_str(&format!(", {} {}", type_non_pointeur, nom));
                } else {
                    params.push_str(&format!(", {}* {}", type_non_pointeur, nom));
                }
            }

            let nom_complet = format!("{}_{}", classe.nom, methode.nom);
            self.ligne(&format!("{} {}({}) {{", type_retour_c, nom_complet, params));
            self.indent += 1;

            let mut types_vars_methode = std::collections::HashMap::new();
            let mut types_params_methode = std::collections::HashMap::new();
            types_vars_methode.insert("soi".to_string(), classe.nom.clone());

            for (nom, type_) in &methode.parametres {
                let type_c = type_vers_c(type_);
                let type_sans_etoile = type_c.trim_end_matches('*').to_string();
                types_vars_methode.insert(nom.clone(), type_sans_etoile);
                types_params_methode.insert(nom.clone(), type_.clone());
            }

            let old_types_vars = std::mem::replace(&mut self.types_vars, types_vars_methode);
            let old_types_params = std::mem::replace(&mut self.types_params, types_params_methode);

            for instruction in &methode.corps {
                self.generer_instruction(instruction, Some(classe))?;
            }

            self.types_vars = old_types_vars;
            self.types_params = old_types_params;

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
            let type_non_pointeur = type_c.trim_end_matches('*');
            if type_c == "void" || type_c == "void*" {
                params.push_str(&format!("void* {}", nom));
            } else if est_type_primitif(&type_c) {
                params.push_str(&format!("{} {}", type_non_pointeur, nom));
            } else {
                params.push_str(&format!("{}* {}", type_non_pointeur, nom));
            }
        }

        self.ligne(&format!("{} {}({}) {{", type_retour_c, nom_c, params));
        self.indent += 1;

        for (nom, type_) in &fonction.parametres {
            let type_c = type_vers_c(type_);
            let type_sans_etoile = type_c.replace("*", "");
            self.types_vars.insert(nom.clone(), type_sans_etoile);
            self.types_params.insert(nom.clone(), type_.clone());
        }

        for instruction in &fonction.corps {
            self.generer_instruction(instruction, None)?;
        }

        for nom in fonction.parametres.iter().map(|(n, _)| n.clone()) {
            self.types_vars.remove(&nom);
            self.types_params.remove(&nom);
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
                let est_tableau = matches!(valeur, Expression::Tableau(_));
                let type_c = match type_ {
                    Some(t) => type_vers_c(t),
                    None => inferer_type_c(valeur),
                };
                let expr = self.generer_expression(valeur, classe_courante)?;

                let type_nom = if type_c == "char*" {
                    "char*".to_string()
                } else if type_c == "char*[]" {
                    "char*[]".to_string()
                } else {
                    type_c.trim_end_matches('*').to_string()
                };
                if est_tableau {
                    let elt_type = if type_c.ends_with("[]") {
                        &type_c[..type_c.len() - 2]
                    } else {
                        type_c.as_str()
                    };
                    self.ligne(&format!("{} {}[] = {};", elt_type, nom, expr));
                } else {
                    self.ligne(&format!("{} {} = {};", type_c, nom, expr));
                }
                self.types_vars.insert(nom.clone(), type_nom);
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
            Instruction::Quitter => {
                self.ligne("break;");
            }
            Instruction::Affiche(expr) => {
                let expr_str = self.generer_expression(expr, classe_courante)?;
                let type_expr = self.inferer_type(expr);
                let format_spec = match type_expr.as_str() {
                    "int" => "%d",
                    "double" => "%f",
                    "char*" => "%s",
                    _ => {
                        if let Expression::Ident(nom) = expr {
                            if let Some(var_type) = self.types_vars.get(nom) {
                                if *var_type == "char*" {
                                    "%s"
                                } else {
                                    "%d"
                                }
                            } else {
                                "%s"
                            }
                        } else {
                            "%s"
                        }
                    }
                };
                self.ligne(&format!("printf(\"{}\\n\", {});", format_spec, expr_str));
            }
            Instruction::Saisie {
                nom,
                type_,
                prompt,
                est_nombre,
            } => {
                if *est_nombre {
                    let type_c = match type_ {
                        Some(t) => type_vers_c(t),
                        None => "int".to_string(),
                    };
                    let format_spec = match type_ {
                        Some(t) => match t {
                            Type::Entier => "%d",
                            Type::Decimal => "%lf",
                            _ => "%d",
                        },
                        None => "%d",
                    };
                    self.ligne(&format!("{} {};", type_c, nom));
                    self.ligne(&format!("printf(\"{}\\n\", \"{}: \");", "%s", prompt));
                    self.ligne(&format!("scanf(\"{}\", &{});", format_spec, nom));
                    self.types_vars.insert(nom.clone(), type_c.replace("*", ""));
                } else {
                    self.ligne(&format!("char {}[256];", nom));
                    self.ligne(&format!("printf(\"{}\\n\", \"{}: \");", "%s", prompt));
                    self.ligne(&format!("fgets({}, 256, stdin);", nom));
                    self.ligne(&format!("{}[strcspn({}, \"\\n\")] = 0;", nom, nom));
                    self.types_vars.insert(nom.clone(), "char*".to_string());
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
                if *op == OperateurBinaire::Addition {
                    let type_g = inferer_type_c(gauche);
                    let type_d = inferer_type_c(droite);
                    if type_g == "char*" || type_d == "char*" {
                        return self.generer_concatenation(gauche, droite, classe_courante);
                    }
                }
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
                            let args_ref: Vec<String> = args_str
                                .iter()
                                .map(|a| {
                                    let type_arg =
                                        self.types_vars.get(a).cloned().unwrap_or_else(|| {
                                            inferer_type_c(&Expression::Ident(a.clone()))
                                        });
                                    if est_type_primitif(&type_arg) {
                                        a.clone()
                                    } else {
                                        format!("&{}", a)
                                    }
                                })
                                .collect();
                            format!("&{}, {}", obj_str, args_ref.join(", "))
                        };
                        Ok(format!("{}({})", nom_complet, args))
                    }
                    Expression::Ident(nom) => {
                        let args_ref: Vec<String> = args_str
                            .iter()
                            .map(|a| {
                                let type_arg =
                                    self.types_vars.get(a).cloned().unwrap_or_else(|| {
                                        inferer_type_c(&Expression::Ident(a.clone()))
                                    });
                                if est_type_primitif(&type_arg) {
                                    a.clone()
                                } else {
                                    format!("&{}", a)
                                }
                            })
                            .collect();
                        Ok(format!("{}({})", nom, args_ref.join(", ")))
                    }
                    _ => Err("Appel non supporte".to_string()),
                }
            }
            Expression::AccesChamp { objet, champ } => {
                let obj_str = self.generer_expression(objet, classe_courante)?;
                let type_obj = self.inferer_type_expr(objet);
                if type_obj == "void*" {
                    if let Expression::Ident(nom) = objet.as_ref() {
                        if let Some(type_) = self.types_params.get(nom) {
                            if matches!(type_, Type::ClasseGenerique) {
                                if let Some(type_real) = self.types_vars.get(nom) {
                                    return Ok(format!(
                                        "(({}.*) {})->{}",
                                        type_real, type_obj, champ
                                    ));
                                }
                            }
                        }
                    }
                    Ok(format!("({})->{}", obj_str, champ))
                } else if matches!(objet.as_ref(), Expression::Soi) {
                    Ok(format!("({}).{}", obj_str, champ))
                } else if type_obj.ends_with('*') {
                    Ok(format!("({})->{}", obj_str, champ))
                } else if let Expression::Ident(nom) = objet.as_ref() {
                    if let Some(type_) = self.types_params.get(nom) {
                        if matches!(type_, Type::Classe(_)) {
                            return Ok(format!("({})->{}", obj_str, champ));
                        }
                    }
                    Ok(format!("({}).{}", obj_str, champ))
                } else {
                    Ok(format!("({}).{}", obj_str, champ))
                }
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
            Expression::Tableau(elements) => {
                let mut init = String::new();
                for (i, elem) in elements.iter().enumerate() {
                    if i > 0 {
                        init.push_str(", ");
                    }
                    let val_str = self.generer_expression(elem, classe_courante)?;
                    init.push_str(&val_str);
                }
                Ok(format!("{{ {} }}", init))
            }
            Expression::TableauTyped(type_elem) => {
                let type_c = type_vers_c(type_elem);
                Ok(format!("{}[]", type_c))
            }
            Expression::AccesTableau { tableau, index } => {
                let tab = self.generer_expression(tableau, classe_courante)?;
                let idx = self.generer_expression(index, classe_courante)?;
                Ok(format!("{}[{}]", tab, idx))
            }
        }
    }

    fn inferer_type_expr(&self, expr: &Expression) -> String {
        match expr {
            Expression::Ident(nom) => self
                .types_vars
                .get(nom)
                .cloned()
                .unwrap_or_else(|| "int".to_string()),
            Expression::Soi => self
                .types_vars
                .get("soi")
                .cloned()
                .unwrap_or_else(|| "int".to_string()),
            _ => inferer_type_c(expr),
        }
    }

    fn est_type_classe(&self, type_: &str) -> bool {
        !type_.is_empty()
            && type_
                .chars()
                .next()
                .map(|c| c.is_uppercase())
                .unwrap_or(false)
    }

    fn ligne(&mut self, texte: impl AsRef<str>) {
        let indent_str = "    ".repeat(self.indent);
        writeln!(self.sortie, "{}{}", indent_str, texte.as_ref()).unwrap();
    }

    fn ligne_debut(&mut self, texte: impl AsRef<str>) {
        let indent_str = "    ".repeat(self.indent);
        let ligne = format!("{}{}", indent_str, texte.as_ref());
        if self.sortie.is_empty() {
            writeln!(self.sortie, "{}", ligne).unwrap();
        } else {
            let pos = self.sortie.find('\n').unwrap_or(0);
            let avant = &self.sortie[..pos];
            let apres = &self.sortie[pos..];
            self.sortie = format!("{}\n{}{}", avant, ligne, apres);
        }
    }

    fn generer_concatenation(
        &mut self,
        gauche: &Expression,
        droite: &Expression,
        classe_courante: Option<&Classe>,
    ) -> Result<String, String> {
        let g = self.generer_expression(gauche, classe_courante)?;
        let d = self.generer_expression(droite, classe_courante)?;

        let type_g = self.inferer_type(gauche);
        let type_d = self.inferer_type(droite);

        let (fmt_g, g_val) = match type_g.as_str() {
            "char*" => ("%s".to_string(), g.clone()),
            "int" => ("%d".to_string(), g.clone()),
            "double" => ("%f".to_string(), g.clone()),
            _ => ("%s".to_string(), g.clone()),
        };

        let (fmt_d, d_val) = match type_d.as_str() {
            "char*" => ("%s".to_string(), d.clone()),
            "int" => ("%d".to_string(), d.clone()),
            "double" => ("%f".to_string(), d.clone()),
            _ => ("%s".to_string(), d.clone()),
        };

        self.temp_count += 1;
        let temp_nom = format!("_tmp{}", self.temp_count);

        self.ligne(&format!("char {}[256];", temp_nom));
        self.ligne(&format!(
            "sprintf({}, \"{} {}\", {}, {});",
            temp_nom, fmt_g, fmt_d, g_val, d_val
        ));

        Ok(temp_nom)
    }

    fn inferer_type(&self, expr: &Expression) -> String {
        match expr {
            Expression::LitEntier(_) => "int".to_string(),
            Expression::LitDecimal(_) => "double".to_string(),
            Expression::LitTexte(_) => "char*".to_string(),
            Expression::LitBooleen(_) => "int".to_string(),
            Expression::Nulle => "void*".to_string(),
            Expression::Ident(nom) => {
                if let Some(type_c) = self.types_vars.get(nom) {
                    type_c.clone()
                } else {
                    "int".to_string()
                }
            }
            Expression::AccesChamp { champ, .. } if champ == "nom" => "char*".to_string(),
            Expression::AccesChamp { .. } => "int".to_string(),
            Expression::Soi => self
                .types_vars
                .get("soi")
                .cloned()
                .unwrap_or_else(|| "int".to_string()),
            Expression::Binaire { op, gauche, droite } => match op {
                OperateurBinaire::Egal
                | OperateurBinaire::Different
                | OperateurBinaire::PlusPetit
                | OperateurBinaire::PlusGrand
                | OperateurBinaire::PlusPetitEgal
                | OperateurBinaire::PlusGrandEgal
                | OperateurBinaire::Et
                | OperateurBinaire::Ou => "int".to_string(),
                OperateurBinaire::Addition => {
                    let type_g = self.inferer_type(gauche);
                    let type_d = self.inferer_type(droite);
                    if type_g == "char*" || type_d == "char*" {
                        "char*".to_string()
                    } else if type_g == "double" || type_d == "double" {
                        "double".to_string()
                    } else {
                        "int".to_string()
                    }
                }
                _ => "int".to_string(),
            },
            Expression::Unaie { op, .. } => match op {
                OperateurUnaie::Negation => "int".to_string(),
                OperateurUnaie::Non => "int".to_string(),
            },
            Expression::Nouveau { classe, .. } => classe.clone(),
            _ => "int".to_string(),
        }
    }
}

fn type_vers_c(type_: &Type) -> String {
    match type_ {
        Type::Entier => "int".to_string(),
        Type::Decimal => "double".to_string(),
        Type::Texte => "char*".to_string(),
        Type::Booleen => "int".to_string(),
        Type::Vide => "void".to_string(),
        Type::ClasseGenerique => "void*".to_string(),
        Type::Classe(nom) if nom == "void*" => "void*".to_string(),
        Type::Classe(nom) => nom.clone(),
        Type::Tableau(type_elem) => {
            let elt_type = type_vers_c(type_elem);
            format!("{}[]", elt_type)
        }
    }
}

fn est_type_primitif(type_: &str) -> bool {
    matches!(type_, "int" | "double" | "char*" | "void")
}

fn est_type_classe(type_: &str) -> bool {
    !type_.is_empty()
        && type_
            .chars()
            .next()
            .map(|c| c.is_uppercase())
            .unwrap_or(false)
}

fn inferer_type_c(expr: &Expression) -> String {
    match expr {
        Expression::LitEntier(_) => "int".to_string(),
        Expression::LitDecimal(_) => "double".to_string(),
        Expression::LitTexte(_) => "char*".to_string(),
        Expression::LitBooleen(_) => "int".to_string(),
        Expression::Nulle => "void*".to_string(),
        Expression::Ident(_) => "int".to_string(),
        Expression::Binaire { op, gauche, droite } => match op {
            OperateurBinaire::Egal
            | OperateurBinaire::Different
            | OperateurBinaire::PlusPetit
            | OperateurBinaire::PlusGrand
            | OperateurBinaire::PlusPetitEgal
            | OperateurBinaire::PlusGrandEgal
            | OperateurBinaire::Et
            | OperateurBinaire::Ou => "int".to_string(),
            OperateurBinaire::Addition => {
                let type_g = inferer_type_c(gauche);
                let type_d = inferer_type_c(droite);
                if type_g == "char*" || type_d == "char*" {
                    "char*".to_string()
                } else if type_g == "double" || type_d == "double" {
                    "double".to_string()
                } else {
                    "int".to_string()
                }
            }
            _ => "int".to_string(),
        },
        Expression::Unaie { op, .. } => match op {
            OperateurUnaie::Negation => "int".to_string(),
            OperateurUnaie::Non => "int".to_string(),
        },
        Expression::Nouveau { classe, .. } => classe.clone(),
        Expression::Tableau(elements) => {
            let type_elem = elements
                .first()
                .map(|e| inferer_type_c(e))
                .unwrap_or_else(|| "int".to_string());
            format!("{}[]", type_elem)
        }
        Expression::TableauTyped(type_elem) => type_vers_c(type_elem),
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
                if type_c == "void*" {
                    Ok("void*".to_string())
                } else {
                    let type_c = type_c.trim_end_matches('*');
                    Ok(type_c.to_string())
                }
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
