use crate::arbre_syntaxique::{
    Champ, Classe, Expression, Fonction, Instruction, Methode, OperateurBinaire, OperateurUnaie,
    Programme, Type,
};
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct EnvironnementTypes {
    pub types_vars: HashMap<String, String>,
    pub types_params: HashMap<String, Type>,
    pub types_listes: HashMap<String, String>,
    pub types_dicts: HashMap<String, String>,
    pub classes: HashMap<String, Vec<Champ>>,
    pub signatures_fonctions: HashMap<String, Fonction>,
    pub signatures_methodes: HashMap<(String, String), Methode>,
}

impl EnvironnementTypes {
    pub fn nouveau() -> Self {
        Self::default()
    }

    pub fn effacer(&mut self) {
        self.types_vars.clear();
        self.types_params.clear();
        self.types_listes.clear();
        self.types_dicts.clear();
        self.classes.clear();
        self.signatures_fonctions.clear();
        self.signatures_methodes.clear();
    }

    pub fn effacer_locaux(&mut self) {
        self.types_vars.clear();
        self.types_params.clear();
        self.types_listes.clear();
        self.types_dicts.clear();
    }

    pub fn enregistrer_programme(&mut self, programme: &Programme) {
        for classe in &programme.classes {
            self.classes.insert(classe.nom.clone(), classe.champs.clone());
            for methode in &classe.methodes {
                self.signatures_methodes
                    .insert((classe.nom.clone(), methode.nom.clone()), methode.clone());
            }
        }
        for fonction in &programme.fonctions {
            self.signatures_fonctions
                .insert(fonction.nom.clone(), fonction.clone());
        }
    }

    pub fn type_champ(&self, classe: &str, champ: &str) -> Option<Type> {
        self.classes
            .get(classe)?
            .iter()
            .find(|c| c.nom == champ)
            .map(|c| c.type_.clone())
    }

    pub fn classe_de_expr(
        &self,
        expr: &Expression,
        classe_courante: Option<&Classe>,
    ) -> Result<String, String> {
        match expr {
            Expression::Ident(nom) => match self.types_vars.get(nom) {
                Some(type_c) if type_c == "void*" => Ok("void*".to_string()),
                Some(type_c) => Ok(type_c.trim_end_matches('*').to_string()),
                None => Err(format!("Variable '{}' inconnue", nom)),
            },
            Expression::Soi => classe_courante
                .map(|c| c.nom.clone())
                .or_else(|| self.types_vars.get("soi").cloned())
                .ok_or_else(|| "soi utilise hors classe".to_string()),
            Expression::Nouveau { classe, .. } => Ok(classe.clone()),
            Expression::AccesChamp { objet, champ } => {
                let classe_objet = self.classe_de_expr(objet, classe_courante)?;
                if classe_objet == "void*" {
                    return Ok("void*".to_string());
                }
                let champs = self
                    .classes
                    .get(&classe_objet)
                    .ok_or_else(|| format!("Classe '{}' inconnue", classe_objet))?;
                champs
                    .iter()
                    .find(|c| &c.nom == champ)
                    .map(|c| type_vers_cible(&c.type_))
                    .ok_or_else(|| {
                        format!("Champ '{}' inconnu dans la classe '{}'", champ, classe_objet)
                    })
            }
            Expression::Appel { appele, .. } => match appele.as_ref() {
                Expression::AccesChamp { objet, champ } => {
                    let classe_objet = self.classe_de_expr(objet, classe_courante)?;
                    self.signatures_methodes
                    .get(&(classe_objet.clone(), champ.clone()))
                    .map(|m| type_vers_cible(&m.type_retour))
                    .ok_or_else(|| format!("Methode '{}.{}' inconnue", classe_objet, champ))
                }
                Expression::Ident(nom) => self
                    .signatures_fonctions
                    .get(nom)
                    .map(|f| type_vers_cible(&f.type_retour))
                    .ok_or_else(|| format!("Fonction '{}' inconnue", nom)),
                _ => Err("Impossible de determiner la classe".to_string()),
            },
            _ => Err("Impossible de determiner la classe".to_string()),
        }
    }

    pub fn construire_env(&mut self, programme: &Programme) {
        self.enregistrer_programme(programme);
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

    pub fn collecter_types_inst(&mut self, inst: &Instruction) {
        match inst {
            Instruction::Var { nom, type_, valeur } => {
                let type_cible = match type_ {
                    Some(t) => type_vers_cible(t),
                    None => {
                        if let Expression::Nouveau { classe, .. } = valeur {
                            classe.clone()
                        } else {
                            inferer_type_cible(valeur)
                        }
                    }
                };
                self.types_vars.insert(nom.clone(), type_cible);
                if matches!(valeur, Expression::Liste(_)) && type_.is_none() {
                    self.types_listes.insert(nom.clone(), "void*".to_string());
                }
                if let Expression::Dictionnaire(paires) = valeur {
                    let val_type = paires
                        .first()
                        .map(|(_, v)| inferer_type_cible(v))
                        .unwrap_or_else(|| "int".to_string());
                    self.types_dicts.insert(nom.clone(), val_type);
                }
                if matches!(valeur, Expression::Appel { appele, .. } if matches!(appele.as_ref(), Expression::Ident(n) if n == "dictionnaire"))
                {
                    self.types_dicts.insert(nom.clone(), "int".to_string());
                }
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
                if let Some(defaut) = branche_alors_defaut {
                    for i in defaut {
                        self.collecter_types_inst(i);
                    }
                }
            }
            Instruction::TantQue { corps, .. }
            | Instruction::PourRange { corps, .. }
            | Instruction::PourIn { corps, .. } => {
                for i in corps {
                    self.collecter_types_inst(i);
                }
            }
            _ => {}
        }
    }

    pub fn inferer_type_expr(&self, expr: &Expression) -> String {
        self.inferer_type(expr)
    }

    pub fn inferer_type(&self, expr: &Expression) -> String {
        match expr {
            Expression::LitEntier(_) => "int".to_string(),
            Expression::LitDecimal(_) => "double".to_string(),
            Expression::LitTexte(_) | Expression::RetourLigne | Expression::Tabulation => {
                "char*".to_string()
            }
            Expression::LitBooleen(_) => "int".to_string(),
            Expression::Nulle => "void*".to_string(),
            Expression::Ident(nom) => self
                .types_vars
                .get(nom)
                .cloned()
                .or_else(|| self.types_params.get(nom).map(type_vers_cible))
                .unwrap_or_else(|| "int".to_string()),
            Expression::Soi => self
                .types_vars
                .get("soi")
                .cloned()
                .unwrap_or_else(|| "int".to_string()),
            Expression::AccesChamp { objet, champ } => {
                if champ == "cle" {
                    if let Expression::Ident(nom) = objet.as_ref() {
                        if let Some(val_type) = self.types_dicts.get(nom) {
                            return val_type.clone();
                        }
                    }
                }
                if champ == "valeur" {
                    if let Expression::Ident(nom) = objet.as_ref() {
                        if let Some(val_type) = self.types_dicts.get(nom) {
                            return format!("{}*", val_type);
                        }
                    }
                }
                match self.classe_de_expr(objet, None) {
                    Ok(classe_objet) => self
                        .type_champ(&classe_objet, champ)
                        .map(|t| type_vers_cible(&t))
                        .unwrap_or_else(|| "int".to_string()),
                    Err(_) if champ == "nom" => "char*".to_string(),
                    Err(_) => "int".to_string(),
                }
            }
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
                OperateurBinaire::Soustraction
                | OperateurBinaire::Multiplication
                | OperateurBinaire::Division
                | OperateurBinaire::Modulo => {
                    let type_g = self.inferer_type(gauche);
                    let type_d = self.inferer_type(droite);
                    if type_g == "double" || type_d == "double" {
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
            Expression::Dictionnaire(_) => "void*".to_string(),
            Expression::Appel { appele, arguments } => {
                if let Expression::AccesChamp { objet, champ } = appele.as_ref() {
                    if champ == "cle" {
                        if let Expression::Ident(nom) = objet.as_ref() {
                            if let Some(val_type) = self.types_dicts.get(nom) {
                                return val_type.clone();
                            }
                        }
                    }
                    if champ == "valeur" && arguments.is_empty() {
                        if let Expression::Appel {
                            appele: inner_appele,
                            arguments: inner_args,
                        } = objet.as_ref()
                        {
                            if let Expression::AccesChamp {
                                objet: inner_objet,
                                champ: inner_champ,
                            } = inner_appele.as_ref()
                            {
                                if inner_champ == "cle" && inner_args.len() == 1 {
                                    if let Expression::Ident(nom) = inner_objet.as_ref() {
                                        if let Some(val_type) = self.types_dicts.get(nom) {
                                            return val_type.clone();
                                        }
                                    }
                                }
                            }
                        }
                        if let Expression::Ident(nom) = objet.as_ref() {
                            if let Some(val_type) = self.types_dicts.get(nom) {
                                return format!("{}*", val_type);
                            }
                        }
                    }
                }
                if let Expression::AccesChamp { objet, champ } = appele.as_ref() {
                    if let Ok(classe_objet) = self.classe_de_expr(objet, None) {
                        if let Some(methode) = self.signatures_methodes.get(&(classe_objet, champ.clone())) {
                            return type_vers_cible(&methode.type_retour);
                        }
                    }
                }
                if let Expression::Ident(nom) = appele.as_ref() {
                    if nom == "dictionnaire" {
                        return "void*".to_string();
                    }
                    if let Some(fonction) = self.signatures_fonctions.get(nom) {
                        return type_vers_cible(&fonction.type_retour);
                    }
                }
                "int".to_string()
            }
            Expression::ListeTaille(_) => "int".to_string(),
            Expression::Tableau(elements) => {
                let type_elem = elements
                    .first()
                    .map(|e| self.inferer_type(e))
                    .unwrap_or_else(|| "int".to_string());
                format!("{}[]", type_elem)
            }
            Expression::TableauTyped(type_elem) => type_vers_cible(type_elem),
            Expression::AccesTableau { tableau, .. } => {
                if let Expression::Ident(nom) = tableau.as_ref() {
                    if let Some(type_elem) = self.types_listes.get(nom) {
                        return type_elem.clone();
                    }
                }
                let type_tab = self.inferer_type(tableau);
                type_tab
                    .strip_suffix("[]")
                    .or_else(|| type_tab.strip_suffix('*'))
                    .unwrap_or("int")
                    .to_string()
            }
            Expression::Liste(elements) => {
                let type_elem = elements
                    .first()
                    .map(|e| self.inferer_type(e))
                    .unwrap_or_else(|| "int".to_string());
                format!("{}*", type_elem)
            }
            Expression::ListeAjoute { liste, .. } | Expression::ListeSupprime { liste, .. } => {
                self.inferer_type(liste)
            }
            _ => "int".to_string(),
        }
    }

    pub fn dict_cle_appel(&self, expr: &Expression) -> Option<(String, Expression)> {
        match expr {
            Expression::Appel { appele, arguments } if arguments.len() == 1 => {
                if let Expression::AccesChamp { objet, champ } = appele.as_ref() {
                    if champ == "cle" {
                        if let Expression::Ident(nom) = objet.as_ref() {
                            return Some((nom.clone(), arguments[0].clone()));
                        }
                    }
                }
                None
            }
            Expression::Appel { appele, arguments } if arguments.is_empty() => {
                if let Expression::AccesChamp { objet, champ } = appele.as_ref() {
                    if champ == "valeur" {
                        if let Expression::Appel {
                            appele: inner_appele,
                            arguments: inner_args,
                        } = objet.as_ref()
                        {
                            if inner_args.len() == 1 {
                                if let Expression::AccesChamp {
                                    objet: inner_objet,
                                    champ: inner_champ,
                                } = inner_appele.as_ref()
                                {
                                    if inner_champ == "cle" {
                                        if let Expression::Ident(nom) = inner_objet.as_ref() {
                                            return Some((nom.clone(), inner_args[0].clone()));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                None
            }
            _ => None,
        }
    }
}

pub fn type_vers_cible(type_: &Type) -> String {
    match type_ {
        Type::Entier => "int".to_string(),
        Type::Decimal => "double".to_string(),
        Type::Texte => "char*".to_string(),
        Type::Booleen => "int".to_string(),
        Type::Vide => "void".to_string(),
        Type::ClasseGenerique => "void*".to_string(),
        Type::Classe(nom) if nom == "void*" => "void*".to_string(),
        Type::Classe(nom) => nom.clone(),
        Type::Tableau(type_elem) => format!("{}[]", type_vers_cible(type_elem)),
        Type::Liste(type_elem) => format!("{}*", type_vers_cible(type_elem)),
        Type::Dictionnaire(_, _) => "void*".to_string(),
    }
}

pub fn est_type_primitif(type_: &str) -> bool {
    matches!(type_, "int" | "double" | "char*" | "void")
}

pub fn inferer_type_cible(expr: &Expression) -> String {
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
                let type_g = inferer_type_cible(gauche);
                let type_d = inferer_type_cible(droite);
                if type_g == "char*" || type_d == "char*" {
                    "char*".to_string()
                } else if type_g == "double" || type_d == "double" {
                    "double".to_string()
                } else {
                    "int".to_string()
                }
            }
            OperateurBinaire::Soustraction
            | OperateurBinaire::Multiplication
            | OperateurBinaire::Division
            | OperateurBinaire::Modulo => {
                let type_g = inferer_type_cible(gauche);
                let type_d = inferer_type_cible(droite);
                if type_g == "double" || type_d == "double" {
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
        Expression::ListeTaille(_) => "int".to_string(),
        Expression::Tableau(elements) => {
            let type_elem = elements
                .first()
                .map(inferer_type_cible)
                .unwrap_or_else(|| "int".to_string());
            format!("{}[]", type_elem)
        }
        Expression::TableauTyped(type_elem) => type_vers_cible(type_elem),
        Expression::Liste(elements) => {
            let type_elem = elements
                .first()
                .map(inferer_type_cible)
                .unwrap_or_else(|| "int".to_string());
            format!("{}*", type_elem)
        }
        Expression::Dictionnaire(_) => "void*".to_string(),
        _ => "int".to_string(),
    }
}

pub fn inferer_classe_expr(
    expr: &Expression,
    classe_courante: Option<&crate::arbre_syntaxique::Classe>,
    types_vars: &HashMap<String, String>,
) -> Result<String, String> {
    let mut env = EnvironnementTypes::nouveau();
    env.types_vars = types_vars.clone();
    env.classe_de_expr(expr, classe_courante)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyseur_lexical::AnalyseurLexical;
    use crate::analyseur_syntaxique::AnalyseurSyntaxique;

    #[test]
    fn test_inference_composition_et_methodes() {
        let source = "\
classe Moteur:
    puissance: (entier)

    fonc force() -> (entier):
        retour soi.puissance * 2

classe Voiture:
    moteur: (Moteur)
    nom: (texte)

fonc principal():
    var v: (Voiture) = Voiture { moteur: Moteur { puissance: 10 }, nom: \"auto\" }
    affiche(v.moteur.puissance)
    affiche(v.moteur.force())
    affiche(v.nom)
";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let prog = parser.analyser().unwrap();
        let mut env = EnvironnementTypes::nouveau();
        env.construire_env(&prog);
        assert_eq!(env.type_champ("Voiture", "moteur"), Some(Type::Classe("Moteur".into())));
        assert_eq!(env.type_champ("Voiture", "nom"), Some(Type::Texte));
        let acces = Expression::AccesChamp {
            objet: Box::new(Expression::AccesChamp {
                objet: Box::new(Expression::Ident("v".into())),
                champ: "moteur".into(),
            }),
            champ: "puissance".into(),
        };
        assert_eq!(env.inferer_type(&acces), "int");
        let appel = Expression::Appel {
            appele: Box::new(acces),
            arguments: vec![],
        };
        assert_eq!(env.inferer_type(&appel), "int");
    }
}
