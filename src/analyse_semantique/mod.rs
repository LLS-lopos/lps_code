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
    pub tailles_tableaux: HashMap<String, usize>,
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
        self.tailles_tableaux.clear();
        self.classes.clear();
        self.signatures_fonctions.clear();
        self.signatures_methodes.clear();
    }

    pub fn effacer_locaux(&mut self) {
        self.types_vars.clear();
        self.types_params.clear();
        self.types_listes.clear();
        self.types_dicts.clear();
        self.tailles_tableaux.clear();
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
                if matches!(
                    nom.as_str(),
                    "option_vide" | "option_valeur" | "succes" | "echec"
                ) {
                    return "void*".to_string();
                }
                if matches!(nom.as_str(), "option_est_present" | "resultat_est_succes") {
                    return "int".to_string();
                }
                if nom == "propager" {
                    return "void*".to_string();
                }
                if nom == "faible_ref" {
                    return "void*".to_string();
                }
                if nom.ends_with("_lire_entier") {
                    return "int".to_string();
                }
                if nom.ends_with("_lire_decimal") {
                    return "double".to_string();
                }
                if nom.ends_with("_lire_texte") {
                    return "char*".to_string();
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

    pub fn valider_programme(&mut self, programme: &Programme) -> Result<(), String> {
        self.effacer();
        self.enregistrer_programme(programme);

        for classe in &programme.classes {
            for methode in &classe.methodes {
                self.effacer_locaux();
                self.types_vars
                    .insert("soi".to_string(), classe.nom.clone());
                self.types_params
                    .insert("soi".to_string(), Type::Classe(classe.nom.clone()));
                for (nom, type_) in &methode.parametres {
                    self.types_vars
                        .insert(nom.clone(), type_vers_cible(type_));
                    self.types_params.insert(nom.clone(), type_.clone());
                }
                let resultat = self.valider_instructions(
                    &methode.corps,
                    Some(&classe.nom),
                    &methode.type_retour,
                );
                if let Err(erreur) = resultat {
                    return Err(erreur_positionnee(
                        &erreur,
                        methode.ligne_declaration,
                        methode.colonne_declaration,
                    ));
                }
            }
        }

        for fonction in &programme.fonctions {
            if fonction.nom == "principal" {
                if !fonction.parametres.is_empty() && fonction.parametres.len() != 2 {
                    return Err(erreur_positionnee(
                        "principal accepte zero parametre, ou argc: (entier) et argv: (tableau(texte))",
                        fonction.ligne_declaration,
                        fonction.colonne_declaration,
                    ));
                }
                if fonction.parametres.len() == 2
                    && (!matches!(&fonction.parametres[0].1, Type::Entier)
                        || !matches!(
                            &fonction.parametres[1].1,
                            Type::Tableau(element) if matches!(element.as_ref(), Type::Texte)
                        ))
                {
                    return Err(erreur_positionnee(
                        "principal attend argc: (entier) et argv: (tableau(texte))",
                        fonction.ligne_declaration,
                        fonction.colonne_declaration,
                    ));
                }
            }
            self.effacer_locaux();
            for (nom, type_) in &fonction.parametres {
                self.types_vars.insert(nom.clone(), type_vers_cible(type_));
                self.types_params.insert(nom.clone(), type_.clone());
            }
            if let Err(erreur) =
                self.valider_instructions(&fonction.corps, None, &fonction.type_retour)
            {
                return Err(erreur_positionnee(
                    &erreur,
                    fonction.ligne_declaration,
                    fonction.colonne_declaration,
                ));
            }
        }
        Ok(())
    }

    fn valider_instructions(
        &mut self,
        instructions: &[Instruction],
        classe_courante: Option<&str>,
        type_retour: &Type,
    ) -> Result<(), String> {
        for instruction in instructions {
            match instruction {
                Instruction::Var { nom, type_, valeur } => {
                    self.valider_expression(valeur, classe_courante)?;
                    if let Expression::Tableau(elements) = valeur {
                        self.tailles_tableaux.insert(nom.clone(), elements.len());
                    }
                    if let Some(type_attendu) = type_ {
                        let type_actuel = self.inferer_type(valeur);
                        if !type_compatible(&type_actuel, type_attendu) {
                            return Err(format!(
                                "Type incompatible pour '{}': '{}' attendu, '{}' trouve",
                                nom,
                                type_vers_cible(type_attendu),
                                type_actuel
                            ));
                        }
                    }
                    let type_reel = type_
                        .as_ref()
                        .map(type_vers_cible)
                        .unwrap_or_else(|| self.inferer_type(valeur));
                    self.types_vars.insert(nom.clone(), type_reel);
                }
                Instruction::Affectation { cible, valeur } => {
                    self.valider_expression(cible, classe_courante)?;
                    self.valider_expression(valeur, classe_courante)?;
                    if self.dict_cle_appel(cible).is_none() {
                        let type_attendu = self.inferer_type(cible);
                        let type_actuel = self.inferer_type(valeur);
                        if !types_cibles_compatibles(&type_actuel, &type_attendu) {
                            return Err(format!(
                                "Affectation incompatible : '{}' attendu, '{}' trouve",
                                type_attendu, type_actuel
                            ));
                        }
                    }
                }
                Instruction::Retour(valeur) => {
                    self.valider_expression(valeur, classe_courante)?;
                    if !type_compatible(&self.inferer_type(valeur), type_retour) {
                        return Err(format!(
                            "Type de retour incompatible : '{}' attendu, '{}' trouve",
                            type_vers_cible(type_retour),
                            self.inferer_type(valeur)
                        ));
                    }
                }
                Instruction::Expression(expr) => {
                    if let Expression::Appel { appele, arguments } = expr {
                        if matches!(appele.as_ref(), Expression::Ident(nom) if nom == "propager") {
                            if !matches!(type_retour, Type::Resultat(_, _)) {
                                return Err(
                                    "propager() doit être utilisé dans une fonction retournant resultat"
                                        .to_string(),
                                );
                            }
                            self.valider_expression(&arguments[0], classe_courante)?;
                            continue;
                        }
                    }
                    self.valider_expression(expr, classe_courante)?;
                }
                Instruction::Affiche(expr) => {
                    self.valider_expression(expr, classe_courante)?;
                }
                Instruction::Saisie { type_, .. } => {
                    if let Some(type_) = type_ {
                        if !matches!(type_, Type::Entier | Type::Decimal | Type::Texte) {
                            return Err("Type invalide pour saisie".to_string());
                        }
                    }
                }
                Instruction::Si {
                    condition,
                    branche_alors,
                    branches_sinon,
                    branche_alors_defaut,
                } => {
                    self.valider_expression(condition, classe_courante)?;
                    self.valider_instructions(branche_alors, classe_courante, type_retour)?;
                    for (condition, corps) in branches_sinon {
                        self.valider_expression(condition, classe_courante)?;
                        self.valider_instructions(corps, classe_courante, type_retour)?;
                    }
                    if let Some(corps) = branche_alors_defaut {
                        self.valider_instructions(corps, classe_courante, type_retour)?;
                    }
                }
                Instruction::TantQue { condition, corps } => {
                    self.valider_expression(condition, classe_courante)?;
                    self.valider_instructions(corps, classe_courante, type_retour)?;
                }
                Instruction::PourRange {
                    debut,
                    fin,
                    pas,
                    corps,
                    ..
                } => {
                    self.valider_expression(debut, classe_courante)?;
                    self.valider_expression(fin, classe_courante)?;
                    self.valider_expression(pas, classe_courante)?;
                    self.valider_instructions(corps, classe_courante, type_retour)?;
                }
                Instruction::PourIn {
                    iterable, corps, ..
                } => {
                    self.valider_expression(iterable, classe_courante)?;
                    self.valider_instructions(corps, classe_courante, type_retour)?;
                }
                Instruction::Quitter => {}
            }
        }
        Ok(())
    }

    fn valider_expression(
        &mut self,
        expression: &Expression,
        classe_courante: Option<&str>,
    ) -> Result<(), String> {
        match expression {
            Expression::Binaire { gauche, droite, .. } => {
                self.valider_expression(gauche, classe_courante)?;
                self.valider_expression(droite, classe_courante)?;
            }
            Expression::Unaie { operande, .. } => {
                self.valider_expression(operande, classe_courante)?;
            }
            Expression::Appel { appele, arguments } => {
                self.valider_expression(appele, classe_courante)?;
                for argument in arguments {
                    self.valider_expression(argument, classe_courante)?;
                }
                self.valider_appel(appele, arguments, classe_courante)?;
            }
            Expression::AppelRange(arguments) => {
                if !(1..=3).contains(&arguments.len()) {
                    return Err("range attend 1 à 3 arguments".to_string());
                }
                for argument in arguments {
                    self.valider_expression(argument, classe_courante)?;
                }
            }
            Expression::AccesChamp { objet, .. } => {
                self.valider_expression(objet, classe_courante)?;
            }
            Expression::Nouveau { classe, champs } => {
                let definition = self
                    .classes
                    .get(classe)
                    .ok_or_else(|| format!("Classe '{}' inconnue", classe))?
                    .clone();
                for (nom_champ, valeur) in champs {
                    self.valider_expression(valeur, classe_courante)?;
                    let champ = definition
                        .iter()
                        .find(|champ| champ.nom == *nom_champ)
                        .ok_or_else(|| {
                            format!("Champ '{}' inconnu dans la classe '{}'", nom_champ, classe)
                        })?;
                    let type_actuel = self.inferer_type(valeur);
                    if !type_compatible(&type_actuel, &champ.type_) {
                        return Err(format!(
                            "Type incompatible pour '{}.{}': '{}' attendu, '{}' trouve",
                            classe,
                            nom_champ,
                            type_vers_cible(&champ.type_),
                            type_actuel
                        ));
                    }
                }
            }
            Expression::AccesTableau { tableau, index } => {
                self.valider_expression(tableau, classe_courante)?;
                self.valider_expression(index, classe_courante)?;
                if !type_compatible(&self.inferer_type(index), &Type::Entier) {
                    return Err(format!(
                        "Indice de tableau invalide : entier attendu, '{}' trouve",
                        self.inferer_type(index)
                    ));
                }
                let taille = match tableau.as_ref() {
                    Expression::Tableau(elements) => Some(elements.len()),
                    Expression::Ident(nom) => self.tailles_tableaux.get(nom).copied(),
                    _ => None,
                };
                if let (Some(taille), Expression::LitEntier(indice)) = (taille, index.as_ref()) {
                    if *indice < 0 || (*indice as usize) >= taille {
                        return Err(format!(
                            "Indice de tableau hors limites : {} pour une taille de {}",
                            indice,
                            taille
                        ));
                    }
                }
            }
            Expression::Liste(elements) => {
                for element in elements {
                    self.valider_expression(element, classe_courante)?;
                }
            }
            Expression::ListeTaille(liste) => self.valider_expression(liste, classe_courante)?,
            Expression::ListeAjoute { liste, valeur } => {
                self.valider_expression(liste, classe_courante)?;
                self.valider_expression(valeur, classe_courante)?;
            }
            Expression::ListeSupprime { liste, index } => {
                self.valider_expression(liste, classe_courante)?;
                self.valider_expression(index, classe_courante)?;
            }
            Expression::Dictionnaire(paires) => {
                for (cle, valeur) in paires {
                    self.valider_expression(cle, classe_courante)?;
                    self.valider_expression(valeur, classe_courante)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn valider_appel(
        &self,
        appele: &Expression,
        arguments: &[Expression],
        classe_courante: Option<&str>,
    ) -> Result<(), String> {
        if let Expression::Ident(nom) = appele {
            match nom.as_str() {
                "liste" | "dictionnaire" if arguments.is_empty() => return Ok(()),
                "taille" if arguments.len() == 1 => return Ok(()),
                "ajoute" | "supprime" if arguments.len() == 2 => return Ok(()),
                "option_vide" if arguments.is_empty() => return Ok(()),
                "option_valeur" | "succes" | "echec" if arguments.len() == 1 => return Ok(()),
                "option_est_present" | "resultat_est_succes" if arguments.len() == 1 => {
                    return Ok(())
                }
                "propager" if arguments.len() == 1 => return Ok(()),
                "faible_ref" if arguments.len() == 1 => return Ok(()),
                nom if (nom.starts_with("option_lire_") || nom.starts_with("resultat_lire_"))
                    && arguments.len() == 1 =>
                {
                    return Ok(())
                }
                "liste" | "dictionnaire" | "taille" | "ajoute" | "supprime" => {
                    return Err(format!(
                        "Appel '{}' avec {} arguments : arité invalide",
                        nom,
                        arguments.len()
                    ));
                }
                _ => {}
            }
            let fonction = self
                .signatures_fonctions
                .get(nom)
                .ok_or_else(|| format!("Fonction '{}' inconnue", nom))?;
            self.valider_signature(nom, &fonction.parametres, arguments)
        } else if let Expression::AccesChamp { objet, champ } = appele {
            if matches!(champ.as_str(), "cle" | "valeur") {
                return Ok(());
            }
            let classe = if matches!(objet.as_ref(), Expression::Soi) {
                classe_courante.map(str::to_string)
            } else {
                self.classe_de_expr(objet, None).ok()
            }
            .ok_or_else(|| format!("Objet de la methode '{}' inconnu", champ))?;
            let methode = self
                .signatures_methodes
                .get(&(classe.clone(), champ.clone()))
                .ok_or_else(|| format!("Methode '{}.{}' inconnue", classe, champ))?;
            self.valider_signature(
                &format!("{}.{}", classe, champ),
                &methode.parametres,
                arguments,
            )
        } else {
            Err("Appel non supporte".to_string())
        }
    }

    fn valider_signature(
        &self,
        nom: &str,
        parametres: &[(String, Type)],
        arguments: &[Expression],
    ) -> Result<(), String> {
        if parametres.len() != arguments.len() {
            return Err(format!(
                "Appel '{}' avec {} arguments, {} attendus",
                nom,
                arguments.len(),
                parametres.len()
            ));
        }
        for ((_, attendu), argument) in parametres.iter().zip(arguments) {
            let actuel = self.inferer_type(argument);
            if !type_compatible(&actuel, attendu) {
                return Err(format!(
                    "Argument incompatible dans '{}' : '{}' attendu, '{}' trouve",
                    nom,
                    type_vers_cible(attendu),
                    actuel
                ));
            }
        }
        Ok(())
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

fn erreur_positionnee(message: &str, ligne: usize, colonne: usize) -> String {
    if message.starts_with("Erreur à la ligne ") {
        message.to_string()
    } else {
        format!("Erreur à la ligne {}, colonne {} : {}", ligne, colonne, message)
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
        // Les valeurs option/resultat utilisent pour l'instant le handle
        // opaque du runtime. Leur représentation heap sera finalisée avec ARC.
        Type::Option(_) | Type::Resultat(_, _) | Type::Faible(_) => "void*".to_string(),
    }
}

fn type_compatible(actuel: &str, attendu: &Type) -> bool {
    let attendu = type_vers_cible(attendu);
    types_cibles_compatibles(actuel, &attendu)
}

fn types_cibles_compatibles(actuel: &str, attendu: &str) -> bool {
    actuel == attendu
        || (actuel == "int" && attendu == "double")
        || (attendu == "void*" && actuel != "void")
        || (actuel.ends_with('*') && actuel.trim_end_matches('*') == attendu)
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

    #[test]
    fn test_validation_arite_et_type_arguments() {
        let source = "fonc addition(a: (entier), b: (entier)) -> (entier):\n    retour a + b\nfonc principal():\n    affiche(addition(1, 2))\n";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let programme = parser.analyser().unwrap();
        let mut env = EnvironnementTypes::nouveau();
        assert!(env.valider_programme(&programme).is_ok());

        let source_invalide =
            "fonc addition(a: (entier), b: (entier)) -> (entier):\n    retour a + b\nfonc principal():\n    affiche(addition(\"x\"))\n";
        let mut lexer = AnalyseurLexical::nouveau(source_invalide);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let programme = parser.analyser().unwrap();
        let mut env = EnvironnementTypes::nouveau();
        let erreur = env.valider_programme(&programme).unwrap_err();
        assert!(erreur.contains("arguments") || erreur.contains("Argument incompatible"));
    }

    #[test]
    fn test_validation_type_retour() {
        let source = "fonc dire() -> (texte):\n    retour 42\nfonc principal():\n    affiche(dire())\n";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let programme = parser.analyser().unwrap();
        let mut env = EnvironnementTypes::nouveau();
        let erreur = env.valider_programme(&programme).unwrap_err();
        assert!(erreur.contains("Type de retour incompatible"));
    }

    #[test]
    fn test_erreurs_semantiques_avec_position() {
        let source = "fonc addition(a: (entier), b: (entier)) -> (entier):\n    retour a + b\n\nfonc principal():\n    affiche(addition(\"x\", 2))\n";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let programme = parser.analyser().unwrap();
        let mut env = EnvironnementTypes::nouveau();
        let erreur = env.valider_programme(&programme).unwrap_err();
        assert!(erreur.starts_with("Erreur à la ligne 4, colonne 1 : "));
        assert!(erreur.contains("Argument incompatible"));
    }

    #[test]
    fn test_validation_affectation_et_champs() {
        let source = "classe Point:\n    x: (entier)\nfonc principal():\n    var p = Point { x: 1 }\n    p.x = \"mauvais\"\n";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let programme = parser.analyser().unwrap();
        let mut env = EnvironnementTypes::nouveau();
        let erreur = env.valider_programme(&programme).unwrap_err();
        assert!(erreur.contains("Affectation incompatible"));

        let source_champ = "classe Point:\n    x: (entier)\nfonc principal():\n    var p = Point { y: 1 }\n";
        let mut lexer = AnalyseurLexical::nouveau(source_champ);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let programme = parser.analyser().unwrap();
        let mut env = EnvironnementTypes::nouveau();
        let erreur = env.valider_programme(&programme).unwrap_err();
        assert!(erreur.contains("Champ 'y' inconnu"));
    }

    #[test]
    fn test_validation_indices_tableaux() {
        let source = "fonc principal():\n    var valeurs = [1, 2]\n    affiche(valeurs[2])\n";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let programme = parser.analyser().unwrap();
        let mut env = EnvironnementTypes::nouveau();
        let erreur = env.valider_programme(&programme).unwrap_err();
        assert!(erreur.contains("hors limites"));

        let source_type = "fonc principal():\n    var valeurs = [1, 2]\n    affiche(valeurs[\"x\"])\n";
        let mut lexer = AnalyseurLexical::nouveau(source_type);
        let mut parser = AnalyseurSyntaxique::nouveau(lexer.analyser().unwrap());
        let programme = parser.analyser().unwrap();
        let mut env = EnvironnementTypes::nouveau();
        let erreur = env.valider_programme(&programme).unwrap_err();
        assert!(erreur.contains("Indice de tableau invalide"));
    }
}
