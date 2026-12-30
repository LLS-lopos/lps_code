use crate::analyseur_lexical::{Jeton, TypeJeton};
use crate::arbre_syntaxique::*;

pub struct AnalyseurSyntaxique {
    jetons: Vec<Jeton>,
    position: usize,
}

impl AnalyseurSyntaxique {
    pub fn nouveau(jetons: Vec<Jeton>) -> Self {
        Self {
            jetons,
            position: 0,
        }
    }

    pub fn analyser(&mut self) -> Result<Programme, String> {
        let mut imports = Vec::new();
        let mut classes = Vec::new();
        let mut fonctions = Vec::new();

        while !self.est_fin() {
            match self.jeton_courant().type_ {
                TypeJeton::Import => imports.push(self.parser_import()?),
                TypeJeton::Dans => imports.push(self.parser_import_selectif()?),
                TypeJeton::Classe => classes.push(self.parser_classe()?),
                TypeJeton::Fonc => fonctions.push(self.parser_fonction()?),
                _ => return Err(self.erreur_attendu("classe, fonc, import ou dans")),
            }
        }

        Ok(Programme {
            imports,
            classes,
            fonctions,
        })
    }

    fn parser_classe(&mut self) -> Result<Classe, String> {
        self.consommer(TypeJeton::Classe)?;
        let nom = self.consommer_ident()?;
        self.consommer(TypeJeton::DeuxPoints)?;
        self.consommer(TypeJeton::DebutBloc)?;

        let mut champs = Vec::new();
        let mut methodes = Vec::new();

        while self.jeton_courant().type_ != TypeJeton::FinBloc && !self.est_fin() {
            if self.jeton_courant().type_ == TypeJeton::Fonc {
                methodes.push(self.parser_methode()?);
            } else {
                champs.push(self.parser_champ()?);
            }
        }

        self.consommer(TypeJeton::FinBloc)?;

        Ok(Classe {
            nom,
            champs,
            methodes,
        })
    }

    fn parser_champ(&mut self) -> Result<Champ, String> {
        let nom = self.consommer_ident()?;
        self.consommer(TypeJeton::DeuxPoints)?;
        let type_ = self.parser_type_parenthese()?;
        Ok(Champ { nom, type_ })
    }

    fn parser_methode(&mut self) -> Result<Methode, String> {
        let position_declaration = self.jeton_courant().clone();
        self.consommer(TypeJeton::Fonc)?;
        let nom = self.consommer_ident()?;
        self.consommer(TypeJeton::ParentheseOuvrante)?;

        let mut parametres = Vec::new();
        if self.jeton_courant().type_ != TypeJeton::ParentheseFermante {
            loop {
                let nom_param = self.consommer_ident()?;
                self.consommer(TypeJeton::DeuxPoints)?;
                let type_ = self.parser_type_parenthese()?;
                parametres.push((nom_param, type_));
                if self.jeton_courant().type_ != TypeJeton::Virgule {
                    break;
                }
                self.avancer();
            }
        }
        self.consommer(TypeJeton::ParentheseFermante)?;

        let type_retour = if self.jeton_courant().type_ == TypeJeton::Fleche {
            self.avancer();
            self.parser_type_parenthese()?
        } else {
            Type::Vide
        };

        self.consommer(TypeJeton::DeuxPoints)?;
        self.consommer(TypeJeton::DebutBloc)?;
        let corps = self.parser_corps_bloc()?;
        self.consommer(TypeJeton::FinBloc)?;

        Ok(Methode {
            nom,
            parametres,
            type_retour,
            corps,
            ligne_declaration: position_declaration.ligne,
            colonne_declaration: position_declaration.colonne,
        })
    }

    fn parser_fonction(&mut self) -> Result<Fonction, String> {
        let position_declaration = self.jeton_courant().clone();
        self.consommer(TypeJeton::Fonc)?;
        let nom = self.consommer_ident()?;
        self.consommer(TypeJeton::ParentheseOuvrante)?;

        let mut parametres = Vec::new();
        if self.jeton_courant().type_ != TypeJeton::ParentheseFermante {
            loop {
                let nom_param = self.consommer_ident()?;
                self.consommer(TypeJeton::DeuxPoints)?;
                let type_ = self.parser_type_parenthese()?;
                parametres.push((nom_param, type_));
                if self.jeton_courant().type_ != TypeJeton::Virgule {
                    break;
                }
                self.avancer();
            }
        }
        self.consommer(TypeJeton::ParentheseFermante)?;

        let type_retour = if self.jeton_courant().type_ == TypeJeton::Fleche {
            self.avancer();
            self.parser_type_parenthese()?
        } else {
            Type::Vide
        };

        self.consommer(TypeJeton::DeuxPoints)?;
        self.consommer(TypeJeton::DebutBloc)?;
        let corps = self.parser_corps_bloc()?;
        self.consommer(TypeJeton::FinBloc)?;

        Ok(Fonction {
            nom,
            parametres,
            type_retour,
            corps,
            ligne_declaration: position_declaration.ligne,
            colonne_declaration: position_declaration.colonne,
        })
    }

    fn parser_type_parenthese(&mut self) -> Result<Type, String> {
        self.consommer(TypeJeton::ParentheseOuvrante)?;
        let type_ = self.parser_type()?;
        self.consommer(TypeJeton::ParentheseFermante)?;
        Ok(type_)
    }

    fn parser_type(&mut self) -> Result<Type, String> {
        match &self.jeton_courant().type_ {
            TypeJeton::Entier => {
                self.avancer();
                Ok(Type::Entier)
            }
            TypeJeton::Decimal => {
                self.avancer();
                Ok(Type::Decimal)
            }
            TypeJeton::Texte => {
                self.avancer();
                Ok(Type::Texte)
            }
            TypeJeton::Booleen => {
                self.avancer();
                Ok(Type::Booleen)
            }
            TypeJeton::Vide => {
                self.avancer();
                Ok(Type::Vide)
            }
            TypeJeton::Classe => {
                self.avancer();
                Ok(Type::ClasseGenerique)
            }
            TypeJeton::Ident(nom) => {
                let nom = nom.clone();
                self.avancer();
                Ok(Type::Classe(nom))
            }
            TypeJeton::Tableau => {
                self.avancer();
                self.consommer(TypeJeton::ParentheseOuvrante)?;
                let type_elem = self.parser_type()?;
                self.consommer(TypeJeton::ParentheseFermante)?;
                Ok(Type::Tableau(Box::new(type_elem)))
            }
            TypeJeton::Liste => {
                self.avancer();
                self.consommer(TypeJeton::ParentheseOuvrante)?;
                let type_elem = self.parser_type()?;
                self.consommer(TypeJeton::ParentheseFermante)?;
                Ok(Type::Liste(Box::new(type_elem)))
            }
            TypeJeton::Dictionnaire => {
                self.avancer();
                self.consommer(TypeJeton::ParentheseOuvrante)?;
                let type_cle = self.parser_type()?;
                self.consommer(TypeJeton::Virgule)?;
                let type_valeur = self.parser_type()?;
                self.consommer(TypeJeton::ParentheseFermante)?;
                Ok(Type::Dictionnaire(Box::new(type_cle), Box::new(type_valeur)))
            }
            TypeJeton::Option => {
                self.avancer();
                self.consommer(TypeJeton::ParentheseOuvrante)?;
                let type_interne = self.parser_type()?;
                self.consommer(TypeJeton::ParentheseFermante)?;
                Ok(Type::Option(Box::new(type_interne)))
            }
            TypeJeton::Resultat => {
                self.avancer();
                self.consommer(TypeJeton::ParentheseOuvrante)?;
                let type_succes = self.parser_type()?;
                self.consommer(TypeJeton::Virgule)?;
                let type_erreur = self.parser_type()?;
                self.consommer(TypeJeton::ParentheseFermante)?;
                Ok(Type::Resultat(
                    Box::new(type_succes),
                    Box::new(type_erreur),
                ))
            }
            TypeJeton::Faible => {
                self.avancer();
                self.consommer(TypeJeton::ParentheseOuvrante)?;
                let type_interne = self.parser_type()?;
                self.consommer(TypeJeton::ParentheseFermante)?;
                Ok(Type::Faible(Box::new(type_interne)))
            }
            _ => Err(self.erreur_attendu("type")),
        }
    }

    fn parser_corps_bloc(&mut self) -> Result<Vec<Instruction>, String> {
        let mut instructions = Vec::new();

        while self.jeton_courant().type_ != TypeJeton::FinBloc && !self.est_fin() {
            instructions.push(self.parser_instruction()?);
        }

        Ok(instructions)
    }

    fn parser_instruction(&mut self) -> Result<Instruction, String> {
        match &self.jeton_courant().type_ {
            TypeJeton::Var => self.parser_declaration_var(),
            TypeJeton::Retour => self.parser_retour(),
            TypeJeton::Si => self.parser_si(),
            TypeJeton::TantQue => self.parser_tant_que(),
            TypeJeton::Pour => self.parser_pour(),
            TypeJeton::Quitter => self.parser_quitter(),
            TypeJeton::Affiche => self.parser_affiche(),
            _ => self.parser_affectation_ou_expression(),
        }
    }

    fn parser_retour(&mut self) -> Result<Instruction, String> {
        self.consommer(TypeJeton::Retour)?;
        let valeur = self.parser_expression()?;
        Ok(Instruction::Retour(valeur))
    }

    fn parser_si(&mut self) -> Result<Instruction, String> {
        self.consommer(TypeJeton::Si)?;
        let condition = self.parser_expression_parenthese()?;
        self.consommer(TypeJeton::DeuxPoints)?;
        self.consommer(TypeJeton::DebutBloc)?;
        let branche_alors = self.parser_corps_bloc()?;
        self.consommer(TypeJeton::FinBloc)?;

        let mut branches_sinon = Vec::new();
        let mut branche_alors_defaut = None;

        while self.jeton_courant().type_ == TypeJeton::Sinon
            || self.jeton_courant().type_ == TypeJeton::Alors
        {
            if self.jeton_courant().type_ == TypeJeton::Alors {
                self.avancer();
                self.consommer(TypeJeton::DeuxPoints)?;
                self.consommer(TypeJeton::DebutBloc)?;
                let corps = self.parser_corps_bloc()?;
                self.consommer(TypeJeton::FinBloc)?;
                branche_alors_defaut = Some(corps);
                break;
            }

            self.avancer();

            if self.jeton_courant().type_ == TypeJeton::ParentheseOuvrante {
                let cond = self.parser_expression_parenthese()?;
                self.consommer(TypeJeton::DeuxPoints)?;
                self.consommer(TypeJeton::DebutBloc)?;
                let corps = self.parser_corps_bloc()?;
                self.consommer(TypeJeton::FinBloc)?;
                branches_sinon.push((cond, corps));
            } else {
                self.consommer(TypeJeton::DeuxPoints)?;
                self.consommer(TypeJeton::DebutBloc)?;
                let corps = self.parser_corps_bloc()?;
                self.consommer(TypeJeton::FinBloc)?;
                branche_alors_defaut = Some(corps);
                break;
            }
        }

        Ok(Instruction::Si {
            condition,
            branche_alors,
            branches_sinon,
            branche_alors_defaut,
        })
    }

    fn parser_tant_que(&mut self) -> Result<Instruction, String> {
        self.consommer(TypeJeton::TantQue)?;
        let condition = self.parser_expression_parenthese()?;
        self.consommer(TypeJeton::DeuxPoints)?;
        self.consommer(TypeJeton::DebutBloc)?;
        let corps = self.parser_corps_bloc()?;
        self.consommer(TypeJeton::FinBloc)?;

        Ok(Instruction::TantQue { condition, corps })
    }

    fn parser_pour(&mut self) -> Result<Instruction, String> {
        self.consommer(TypeJeton::Pour)?;
        let var_nom = self.consomm_nom_var()?;
        self.consommer(TypeJeton::Dans)?;

        let iterable = self.parser_expression()?;

        self.consommer(TypeJeton::DeuxPoints)?;
        self.consommer(TypeJeton::DebutBloc)?;
        let corps = self.parser_corps_bloc()?;
        self.consommer(TypeJeton::FinBloc)?;

        match iterable {
            Expression::AppelRange(arguments) => {
                let n = arguments.len();
                let (debut, fin, pas) = match n {
                    1 => (
                        Box::new(Expression::LitEntier(0)),
                        Box::new(arguments[0].clone()),
                        Box::new(Expression::LitEntier(1)),
                    ),
                    2 => (
                        Box::new(arguments[0].clone()),
                        Box::new(arguments[1].clone()),
                        Box::new(Expression::LitEntier(1)),
                    ),
                    3 => (
                        Box::new(arguments[0].clone()),
                        Box::new(arguments[1].clone()),
                        Box::new(arguments[2].clone()),
                    ),
                    _ => return Err("range attend 1 à 3 arguments".to_string()),
                };
                Ok(Instruction::PourRange {
                    var: var_nom,
                    debut,
                    fin,
                    pas,
                    corps,
                })
            }
            _ => Ok(Instruction::PourIn {
                var: var_nom,
                iterable: Box::new(iterable),
                corps,
            }),
        }
    }

    fn parser_quitter(&mut self) -> Result<Instruction, String> {
        self.consommer(TypeJeton::Quitter)?;
        Ok(Instruction::Quitter)
    }

    fn parser_affiche(&mut self) -> Result<Instruction, String> {
        self.consommer(TypeJeton::Affiche)?;
        self.consommer(TypeJeton::ParentheseOuvrante)?;
        let expr = self.parser_expression()?;
        self.consommer(TypeJeton::ParentheseFermante)?;

        Ok(Instruction::Affiche(expr))
    }

    fn parser_import(&mut self) -> Result<Import, String> {
        self.consommer(TypeJeton::Import)?;
        let module = self.parser_chemin_module()?;
        Ok(Import {
            module,
            symboles: Vec::new(),
        })
    }

    fn parser_import_selectif(&mut self) -> Result<Import, String> {
        self.consommer(TypeJeton::Dans)?;
        if let TypeJeton::LitTexte(module) = &self.jeton_courant().type_ {
            let module = module.clone();
            let ligne = self.jeton_courant().ligne;
            let colonne = self.jeton_courant().colonne;
            self.avancer();
            self.consommer(TypeJeton::Importer)?;
            let symboles = self.parser_symboles_importer(ligne, colonne)?;
            return Ok(Import { module, symboles });
        }
        let module = self.parser_chemin_module()?;
        self.consommer(TypeJeton::Import)?;
        let symboles = self.parser_liste_symboles()?;
        Ok(Import { module, symboles })
    }

    fn parser_symboles_importer(&mut self, ligne: usize, colonne: usize) -> Result<Vec<String>, String> {
        match &self.jeton_courant().type_ {
            TypeJeton::Tout => {
                self.avancer();
                Ok(Vec::new())
            }
            TypeJeton::LitTexte(liste) => {
                let liste = liste.clone();
                self.avancer();
                let symboles: Vec<String> = liste
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect();
                if symboles.is_empty() || symboles.iter().any(|s| s.is_empty()) {
                    return Err(format!(
                        "Erreur à la ligne {}, colonne {} : liste de symboles vide ou mal formee",
                        ligne, colonne
                    ));
                }
                Ok(symboles)
            }
            _ => Err(self.erreur_attendu("_all ou liste de symboles entre guillemets")),
        }
    }

    fn parser_chemin_module(&mut self) -> Result<String, String> {
        self.consommer(TypeJeton::ParentheseOuvrante)?;
        let mut chemin = String::new();

        while self.jeton_courant().type_ != TypeJeton::ParentheseFermante && !self.est_fin() {
            match &self.jeton_courant().type_ {
                TypeJeton::Ident(s) => chemin.push_str(s),
                TypeJeton::Point => chemin.push('.'),
                TypeJeton::Divise => chemin.push('/'),
                TypeJeton::Moins => chemin.push('-'),
                _ => {
                    return Err(self.erreur_attendu(
                        "chemin de module (identifiants, points, slash)",
                    ))
                }
            }
            self.avancer();
        }

        self.consommer(TypeJeton::ParentheseFermante)?;

        if chemin.is_empty() {
            return Err("Erreur : chemin de module vide".to_string());
        }

        Ok(chemin)
    }

    fn parser_liste_symboles(&mut self) -> Result<Vec<String>, String> {
        self.consommer(TypeJeton::ParentheseOuvrante)?;
        let mut symboles = Vec::new();

        if self.jeton_courant().type_ != TypeJeton::ParentheseFermante {
            loop {
                let nom = self.consommer_ident()?;
                symboles.push(nom);
                if self.jeton_courant().type_ == TypeJeton::Virgule {
                    self.avancer();
                } else {
                    break;
                }
            }
        }

        self.consommer(TypeJeton::ParentheseFermante)?;

        if symboles.is_empty() {
            return Err("Erreur : aucun symbole importe".to_string());
        }

        Ok(symboles)
    }

    fn parser_declaration_var(&mut self) -> Result<Instruction, String> {
        self.consommer(TypeJeton::Var)?;
        let nom_var = self.consomm_nom_var()?;

        let type_ = if self.jeton_courant().type_ == TypeJeton::DeuxPoints {
            self.avancer();
            Some(self.parser_type_parenthese()?)
        } else {
            None
        };

        self.consommer(TypeJeton::Egal)?;

        if self.jeton_courant().type_ == TypeJeton::Saisie
            || self.jeton_courant().type_ == TypeJeton::SaisieNombre
        {
            let est_nombre = self.jeton_courant().type_ == TypeJeton::SaisieNombre;

            if est_nombre {
                self.consommer(TypeJeton::SaisieNombre)?;
            } else {
                self.consommer(TypeJeton::Saisie)?;
            }
            self.consommer(TypeJeton::ParentheseOuvrante)?;

            let prompt = match &self.jeton_courant().type_ {
                TypeJeton::LitTexte(s) => {
                    let p = s.clone();
                    self.avancer();
                    p
                }
                _ => return Err(self.erreur_attendu("texte pour le prompt")),
            };

            self.consommer(TypeJeton::ParentheseFermante)?;

            Ok(Instruction::Saisie {
                nom: nom_var,
                type_,
                prompt,
                est_nombre,
            })
        } else {
            let valeur = self.parser_expression()?;
            Ok(Instruction::Var {
                nom: nom_var,
                type_,
                valeur,
            })
        }
    }

    fn parser_affectation_ou_expression(&mut self) -> Result<Instruction, String> {
        let expr = self.parser_expression()?;

        match self.jeton_courant().type_ {
            TypeJeton::Egal => {
                self.avancer();
                let valeur = self.parser_expression()?;
                Ok(Instruction::Affectation {
                    cible: expr,
                    valeur,
                })
            }
            TypeJeton::PlusEgal => {
                self.avancer();
                let valeur = self.parser_expression()?;
                Ok(Instruction::Affectation {
                    cible: expr.clone(),
                    valeur: Expression::Binaire {
                        gauche: Box::new(expr),
                        op: OperateurBinaire::Addition,
                        droite: Box::new(valeur),
                    },
                })
            }
            TypeJeton::MoinsEgal => {
                self.avancer();
                let valeur = self.parser_expression()?;
                Ok(Instruction::Affectation {
                    cible: expr.clone(),
                    valeur: Expression::Binaire {
                        gauche: Box::new(expr),
                        op: OperateurBinaire::Soustraction,
                        droite: Box::new(valeur),
                    },
                })
            }
            TypeJeton::FoisEgal => {
                self.avancer();
                let valeur = self.parser_expression()?;
                Ok(Instruction::Affectation {
                    cible: expr.clone(),
                    valeur: Expression::Binaire {
                        gauche: Box::new(expr),
                        op: OperateurBinaire::Multiplication,
                        droite: Box::new(valeur),
                    },
                })
            }
            TypeJeton::DiviseEgal => {
                self.avancer();
                let valeur = self.parser_expression()?;
                Ok(Instruction::Affectation {
                    cible: expr.clone(),
                    valeur: Expression::Binaire {
                        gauche: Box::new(expr),
                        op: OperateurBinaire::Division,
                        droite: Box::new(valeur),
                    },
                })
            }
            TypeJeton::ModuloEgal => {
                self.avancer();
                let valeur = self.parser_expression()?;
                Ok(Instruction::Affectation {
                    cible: expr.clone(),
                    valeur: Expression::Binaire {
                        gauche: Box::new(expr),
                        op: OperateurBinaire::Modulo,
                        droite: Box::new(valeur),
                    },
                })
            }
            _ => Ok(Instruction::Expression(expr)),
        }
    }

    fn parser_expression_parenthese(&mut self) -> Result<Expression, String> {
        self.consommer(TypeJeton::ParentheseOuvrante)?;
        let expr = self.parser_expression()?;
        self.consommer(TypeJeton::ParentheseFermante)?;
        Ok(expr)
    }

    fn parser_expression(&mut self) -> Result<Expression, String> {
        self.parser_ou()
    }

    fn parser_ou(&mut self) -> Result<Expression, String> {
        let mut gauche = self.parser_et()?;

        while self.jeton_courant().type_ == TypeJeton::Ou {
            self.avancer();
            let droite = self.parser_et()?;
            gauche = Expression::Binaire {
                gauche: Box::new(gauche),
                op: OperateurBinaire::Ou,
                droite: Box::new(droite),
            };
        }

        Ok(gauche)
    }

    fn parser_et(&mut self) -> Result<Expression, String> {
        let mut gauche = self.parser_egalite()?;

        while self.jeton_courant().type_ == TypeJeton::Et {
            self.avancer();
            let droite = self.parser_egalite()?;
            gauche = Expression::Binaire {
                gauche: Box::new(gauche),
                op: OperateurBinaire::Et,
                droite: Box::new(droite),
            };
        }

        Ok(gauche)
    }

    fn parser_egalite(&mut self) -> Result<Expression, String> {
        let mut gauche = self.parser_comparaison()?;

        loop {
            let op = match self.jeton_courant().type_ {
                TypeJeton::DoubleEgal => OperateurBinaire::Egal,
                TypeJeton::Different => OperateurBinaire::Different,
                _ => break,
            };
            self.avancer();
            let droite = self.parser_comparaison()?;
            gauche = Expression::Binaire {
                gauche: Box::new(gauche),
                op,
                droite: Box::new(droite),
            };
        }

        Ok(gauche)
    }

    fn parser_comparaison(&mut self) -> Result<Expression, String> {
        let mut gauche = self.parser_addition()?;

        loop {
            let op = match self.jeton_courant().type_ {
                TypeJeton::PlusPetit => OperateurBinaire::PlusPetit,
                TypeJeton::PlusGrand => OperateurBinaire::PlusGrand,
                TypeJeton::PlusPetitEgal => OperateurBinaire::PlusPetitEgal,
                TypeJeton::PlusGrandEgal => OperateurBinaire::PlusGrandEgal,
                _ => break,
            };
            self.avancer();
            let droite = self.parser_addition()?;
            gauche = Expression::Binaire {
                gauche: Box::new(gauche),
                op,
                droite: Box::new(droite),
            };
        }

        Ok(gauche)
    }

    fn parser_addition(&mut self) -> Result<Expression, String> {
        let mut gauche = self.parser_multiplication()?;

        loop {
            let op = match self.jeton_courant().type_ {
                TypeJeton::Plus => OperateurBinaire::Addition,
                TypeJeton::Moins => OperateurBinaire::Soustraction,
                _ => break,
            };
            self.avancer();
            let droite = self.parser_multiplication()?;
            gauche = Expression::Binaire {
                gauche: Box::new(gauche),
                op,
                droite: Box::new(droite),
            };
        }

        Ok(gauche)
    }

    fn parser_multiplication(&mut self) -> Result<Expression, String> {
        let mut gauche = self.parser_unaire()?;

        loop {
            let op = match self.jeton_courant().type_ {
                TypeJeton::Fois => OperateurBinaire::Multiplication,
                TypeJeton::Divise => OperateurBinaire::Division,
                TypeJeton::Modulo => OperateurBinaire::Modulo,
                _ => break,
            };
            self.avancer();
            let droite = self.parser_unaire()?;
            gauche = Expression::Binaire {
                gauche: Box::new(gauche),
                op,
                droite: Box::new(droite),
            };
        }

        Ok(gauche)
    }

    fn parser_unaire(&mut self) -> Result<Expression, String> {
        if self.jeton_courant().type_ == TypeJeton::Non
            || self.jeton_courant().type_ == TypeJeton::Moins
        {
            let op = match self.jeton_courant().type_ {
                TypeJeton::Non => OperateurUnaie::Non,
                TypeJeton::Moins => OperateurUnaie::Negation,
                _ => unreachable!(),
            };
            self.avancer();
            let operande = self.parser_unaire()?;
            return Ok(Expression::Unaie {
                op,
                operande: Box::new(operande),
            });
        }

        self.parser_primaire()
    }

    fn parser_primaire(&mut self) -> Result<Expression, String> {
        match &self.jeton_courant().type_ {
            TypeJeton::LitEntier(v) => {
                let v = *v;
                self.avancer();
                Ok(Expression::LitEntier(v))
            }
            TypeJeton::LitDecimal(v) => {
                let v = *v;
                self.avancer();
                Ok(Expression::LitDecimal(v))
            }
            TypeJeton::LitTexte(v) => {
                let v = v.clone();
                self.avancer();
                Ok(Expression::LitTexte(v))
            }
            TypeJeton::Vrai => {
                self.avancer();
                Ok(Expression::LitBooleen(true))
            }
            TypeJeton::Faux => {
                self.avancer();
                Ok(Expression::LitBooleen(false))
            }
            TypeJeton::Nulle => {
                self.avancer();
                Ok(Expression::Nulle)
            }
            TypeJeton::Soi => {
                self.avancer();
                self.parser_suite_ident(Expression::Soi)
            }
            TypeJeton::Ident(_) => {
                let nom = match self.jeton_courant().type_ {
                    TypeJeton::Ident(ref n) => n.clone(),
                    _ => unreachable!(),
                };
                self.avancer();

                if self.jeton_courant().type_ == TypeJeton::AccoladeOuvrante {
                    self.avancer();
                    let mut champs = Vec::new();
                    if self.jeton_courant().type_ != TypeJeton::AccoladeFermante {
                        loop {
                            let champ_nom = self.consommer_ident()?;
                            self.consommer(TypeJeton::DeuxPoints)?;
                            let valeur = self.parser_expression()?;
                            champs.push((champ_nom, valeur));
                            if self.jeton_courant().type_ != TypeJeton::Virgule {
                                break;
                            }
                            self.avancer();
                        }
                    }
                    self.consommer(TypeJeton::AccoladeFermante)?;
                    return Ok(Expression::Nouveau {
                        classe: nom,
                        champs,
                    });
                }

                self.parser_suite_ident(Expression::Ident(nom))
            }
            TypeJeton::ParentheseOuvrante => {
                self.avancer();
                let expr = self.parser_expression()?;
                self.consommer(TypeJeton::ParentheseFermante)?;
                Ok(expr)
            }
            TypeJeton::CrochetOuvrant => {
                self.avancer();
                let mut elements = Vec::new();
                if self.jeton_courant().type_ != TypeJeton::CrochetFermant {
                    loop {
                        let elem = self.parser_expression()?;
                        elements.push(elem);
                        if self.jeton_courant().type_ != TypeJeton::Virgule {
                            break;
                        }
                        self.avancer();
                    }
                }
                self.consommer(TypeJeton::CrochetFermant)?;
                Ok(Expression::Tableau(elements))
            }
            TypeJeton::Tableau => {
                self.avancer();
                self.consommer(TypeJeton::ParentheseOuvrante)?;
                let type_elem = self.parser_type()?;
                self.consommer(TypeJeton::ParentheseFermante)?;
                Ok(Expression::TableauTyped(Box::new(type_elem)))
            }
            TypeJeton::Dictionnaire
            | TypeJeton::Liste
            | TypeJeton::Ajoute
            | TypeJeton::Taille
            | TypeJeton::Supprime => {
                let nom = match self.jeton_courant().type_ {
                    TypeJeton::Liste => "liste",
                    TypeJeton::Ajoute => "ajoute",
                    TypeJeton::Taille => "taille",
                    TypeJeton::Supprime => "supprime",
                    TypeJeton::Dictionnaire => "dictionnaire",
                    _ => "",
                }
                .to_string();
                self.avancer();
                self.parser_suite_ident(Expression::Ident(nom))
            }
            TypeJeton::Retour => {
                self.avancer();
                self.consommer(TypeJeton::ParentheseOuvrante)?;
                self.consommer(TypeJeton::ParentheseFermante)?;
                Ok(Expression::RetourLigne)
            }
            TypeJeton::Tabulation => {
                self.avancer();
                self.consommer(TypeJeton::ParentheseOuvrante)?;
                self.consommer(TypeJeton::ParentheseFermante)?;
                Ok(Expression::Tabulation)
            }
            TypeJeton::AccoladeOuvrante => {
                self.avancer();
                let mut paires = Vec::new();
                if self.jeton_courant().type_ != TypeJeton::AccoladeFermante {
                    loop {
                        let cle = self.parser_expression()?;
                        self.consommer(TypeJeton::DeuxPoints)?;
                        let valeur = self.parser_expression()?;
                        paires.push((cle, valeur));
                        if self.jeton_courant().type_ == TypeJeton::Virgule {
                            self.avancer();
                        } else {
                            break;
                        }
                    }
                }
                self.consommer(TypeJeton::AccoladeFermante)?;
                Ok(Expression::Dictionnaire(paires))
            }
            _ => Err(self.erreur_attendu("expression")),
        }
    }

    fn parser_suite_ident(&mut self, mut expr: Expression) -> Result<Expression, String> {
        loop {
            match self.jeton_courant().type_ {
                TypeJeton::Point => {
                    self.avancer();
                    let champ = self.consommer_ident()?;
                    expr = Expression::AccesChamp {
                        objet: Box::new(expr),
                        champ,
                    };
                }
                TypeJeton::CrochetOuvrant => {
                    self.avancer();
                    let index = self.parser_expression()?;
                    self.consommer(TypeJeton::CrochetFermant)?;
                    expr = Expression::AccesTableau {
                        tableau: Box::new(expr),
                        index: Box::new(index),
                    };
                }
                TypeJeton::ParentheseOuvrante => {
                    self.avancer();

                    if let Expression::Ident(nom) = &expr {
                        if nom == "liste" {
                            if self.jeton_courant().type_ == TypeJeton::ParentheseFermante {
                                self.avancer();
                                return Ok(Expression::Liste(Vec::new()));
                            }
                        } else if nom == "taille"
                            || nom == "ajoute"
                            || nom == "supprime"
                            || nom == "range"
                        {
                            let mut args = Vec::new();
                            while self.jeton_courant().type_ != TypeJeton::ParentheseFermante {
                                args.push(self.parser_expression()?);
                                if self.jeton_courant().type_ == TypeJeton::Virgule {
                                    self.avancer();
                                } else {
                                    break;
                                }
                            }
                            self.consommer(TypeJeton::ParentheseFermante)?;

                            if nom == "taille" && args.len() == 1 {
                                return Ok(Expression::ListeTaille(Box::new(
                                    args.into_iter().next().unwrap(),
                                )));
                            } else if nom == "ajoute" && args.len() == 2 {
                                return Ok(Expression::ListeAjoute {
                                    liste: Box::new(args[0].clone()),
                                    valeur: Box::new(args[1].clone()),
                                });
                            } else if nom == "supprime" && args.len() == 2 {
                                return Ok(Expression::ListeSupprime {
                                    liste: Box::new(args[0].clone()),
                                    index: Box::new(args[1].clone()),
                                });
                            } else if nom == "range" {
                                return Ok(Expression::AppelRange(args));
                            }
                            return Ok(Expression::Appel {
                                appele: Box::new(expr.clone()),
                                arguments: args,
                            });
                        } else if nom == "retour" {
                            self.consommer(TypeJeton::ParentheseFermante)?;
                            return Ok(Expression::RetourLigne);
                        } else if nom == "tab" {
                            self.consommer(TypeJeton::ParentheseFermante)?;
                            return Ok(Expression::Tabulation);
                        }
                    }

                    let mut arguments = Vec::new();
                    if self.jeton_courant().type_ != TypeJeton::ParentheseFermante {
                        loop {
                            arguments.push(self.parser_expression()?);
                            if self.jeton_courant().type_ != TypeJeton::Virgule {
                                break;
                            }
                            self.avancer();
                        }
                    }
                    self.consommer(TypeJeton::ParentheseFermante)?;

                    if let Expression::Ident(nom) = &expr {
                        if nom == "liste" {
                            return Ok(Expression::Liste(Vec::new()));
                        } else if nom == "taille" && arguments.len() == 1 {
                            return Ok(Expression::ListeTaille(Box::new(
                                arguments.into_iter().next().unwrap(),
                            )));
                        } else if nom == "ajoute" && arguments.len() == 2 {
                            let liste = arguments[0].clone();
                            let valeur = arguments[1].clone();
                            return Ok(Expression::ListeAjoute {
                                liste: Box::new(liste),
                                valeur: Box::new(valeur),
                            });
                        } else if nom == "supprime" && arguments.len() == 2 {
                            return Ok(Expression::ListeSupprime {
                                liste: Box::new(arguments[0].clone()),
                                index: Box::new(arguments[1].clone()),
                            });
                        } else if nom == "retour" {
                            return Ok(Expression::RetourLigne);
                        } else if nom == "tab" {
                            return Ok(Expression::Tabulation);
                        }
                    }

                    expr = Expression::Appel {
                        appele: Box::new(expr),
                        arguments,
                    };
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn consommer(&mut self, type_attendu: TypeJeton) -> Result<Jeton, String> {
        if self.jeton_courant().type_ == type_attendu {
            let jeton = self.jeton_courant().clone();
            self.avancer();
            Ok(jeton)
        } else {
            Err(self.erreur_attendu(&format!("{:?}", type_attendu)))
        }
    }

    fn consommer_ident(&mut self) -> Result<String, String> {
        match &self.jeton_courant().type_ {
            TypeJeton::Ident(nom) => {
                let nom = nom.clone();
                self.avancer();
                Ok(nom)
            }
            _ => Err(self.erreur_attendu("identifiant")),
        }
    }

    fn consomm_nom_var(&mut self) -> Result<String, String> {
        match &self.jeton_courant().type_ {
            TypeJeton::Ident(nom) => {
                let nom = nom.clone();
                self.avancer();
                Ok(nom)
            }
            TypeJeton::Dictionnaire
            | TypeJeton::Liste
            | TypeJeton::Taille
            | TypeJeton::Ajoute
            | TypeJeton::Supprime => {
                let nom = match self.jeton_courant().type_ {
                    TypeJeton::Liste => "liste",
                    TypeJeton::Taille => "taille",
                    TypeJeton::Ajoute => "ajoute",
                    TypeJeton::Supprime => "supprime",
                    TypeJeton::Dictionnaire => "dictionnaire",
                    _ => "",
                }
                .to_string();
                self.avancer();
                Ok(nom)
            }
            _ => Err(self.erreur_attendu("nom de variable")),
        }
    }

    fn jeton_courant(&self) -> &Jeton {
        &self.jetons[self.position]
    }

    fn avancer(&mut self) {
        if self.position < self.jetons.len() - 1 {
            self.position += 1;
        }
    }

    fn est_fin(&self) -> bool {
        self.position >= self.jetons.len() - 1
            || self.jetons[self.position].type_ == TypeJeton::FinFichier
    }

    fn erreur_attendu(&self, message: &str) -> String {
        format!(
            "Erreur à la ligne {}, colonne {} : attendu {}, trouvé {:?}",
            self.jeton_courant().ligne,
            self.jeton_courant().colonne,
            message,
            self.jeton_courant().type_
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyseur_lexical::AnalyseurLexical;

    fn parser_source(source: &str) -> Programme {
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();
        let mut parser = AnalyseurSyntaxique::nouveau(jetons);
        parser.analyser().unwrap()
    }

    #[test]
    fn test_classe_simple() {
        let source = "classe Compteur:\n    valeur: (entier)\n\n    fonc incrementer() -> (entier):\n        retour soi.valeur + 1\n";
        let programme = parser_source(source);
        assert_eq!(programme.classes.len(), 1);
        assert_eq!(programme.classes[0].nom, "Compteur");
        assert_eq!(programme.classes[0].champs.len(), 1);
        assert_eq!(programme.classes[0].methodes.len(), 1);
    }

    #[test]
    fn test_fonction_principale() {
        let source = "fonc principal():\n    var x = 5 + 3\n    affiche(x)\n";
        let programme = parser_source(source);
        assert_eq!(programme.fonctions.len(), 1);
        assert_eq!(programme.fonctions[0].nom, "principal");
    }

    #[test]
    fn test_si_sinon() {
        let source = "fonc verifier():\n    var x = 10\n    si (x > 5):\n        affiche(\"grand\")\n    sinon:\n        affiche(\"petit\")\n";
        let programme = parser_source(source);
        assert_eq!(programme.fonctions.len(), 1);
    }

    #[test]
    fn test_si_sinon_si_alors() {
        let source = "fonc note(n: (entier)):\n    si (n >= 16):\n        affiche(\"tres bien\")\n    sinon (n >= 14):\n        affiche(\"bien\")\n    alors:\n        affiche(\"recalé\")\n";
        let programme = parser_source(source);
        assert_eq!(programme.fonctions.len(), 1);
    }

    #[test]
    fn test_tant_que() {
        let source = "fonc boucler():\n    var i = 0\n    tantque (i < 10):\n        i = i + 1\n";
        let programme = parser_source(source);
        assert_eq!(programme.fonctions.len(), 1);
    }

    #[test]
    fn test_pour() {
        let source = "fonc compter():\n    pour i dans range(10):\n        affiche(i)\n";
        let programme = parser_source(source);
        assert_eq!(programme.fonctions.len(), 1);
    }

    #[test]
    fn test_creation_objet() {
        let source = "fonc principal():\n    var p = Personne { nom: \"Alice\", age: 30 }\n    affiche(p.nom)\n";
        let programme = parser_source(source);
        assert_eq!(programme.fonctions.len(), 1);
    }

    #[test]
    fn test_parametres_types() {
        let source = "fonc ajouter(a: (entier), b: (entier)) -> (entier):\n    retour a + b\n";
        let programme = parser_source(source);
        assert_eq!(programme.fonctions.len(), 1);
        assert_eq!(programme.fonctions[0].parametres.len(), 2);
    }

    #[test]
    fn test_import_simple() {
        let source = "import (dos/mon_module)\nfonc principal():\n    affiche(1)\n";
        let programme = parser_source(source);
        assert_eq!(programme.imports.len(), 1);
        assert_eq!(programme.imports[0].module, "dos/mon_module");
        assert!(programme.imports[0].symboles.is_empty());
    }

    #[test]
    fn test_import_selectif() {
        let source = "dans (mon_module) import (ClasseA, fonc_a)\n";
        let programme = parser_source(source);
        assert_eq!(programme.imports.len(), 1);
        assert_eq!(programme.imports[0].module, "mon_module");
        assert_eq!(programme.imports[0].symboles, vec!["ClasseA", "fonc_a"]);
    }

    #[test]
    fn test_import_importer_all() {
        let source = "dans \"mon fichier\" importer _all\nfonc principal():\n    affiche(1)\n";
        let programme = parser_source(source);
        assert_eq!(programme.imports.len(), 1);
        assert_eq!(programme.imports[0].module, "mon fichier");
        assert!(programme.imports[0].symboles.is_empty());
    }

    #[test]
    fn test_import_importer_symboles() {
        let source = "dans \"mon_fichier\" importer \"ma_fonction_1, ma_fonction_2\"\n";
        let programme = parser_source(source);
        assert_eq!(programme.imports.len(), 1);
        assert_eq!(programme.imports[0].module, "mon_fichier");
        assert_eq!(
            programme.imports[0].symboles,
            vec!["ma_fonction_1", "ma_fonction_2"]
        );
    }

    #[test]
    fn test_import_importer_erreurs() {
        for source in [
            "dans \"mon_fichier\" importer \"\"\n",
            "dans \"mon_fichier\" importer \"a, \"\n",
            "dans \"mon_fichier\" \"_all\"\n",
            "dans \"mon_fichier\" importer autre\n",
        ] {
            let mut lexer = AnalyseurLexical::nouveau(source);
            let jetons = lexer.analyser().unwrap();
            let mut parser = AnalyseurSyntaxique::nouveau(jetons);
            assert!(
                parser.analyser().is_err(),
                "source invalide acceptee: {}",
                source
            );
        }
    }

    #[test]
    fn test_import_selectif_vide_erreur() {
        let mut lexer = AnalyseurLexical::nouveau("dans (mon_module) import ()\n");
        let jetons = lexer.analyser().unwrap();
        let mut parser = AnalyseurSyntaxique::nouveau(jetons);
        assert!(parser.analyser().is_err());
    }

    #[test]
    fn test_dictionnaire_litteral_et_acces() {
        let source = "fonc principal():\n    var d = {\"un\": 1, \"deux\": 2}\n    affiche(d.cle(\"un\"))\n    d.cle(\"un\") = 3\n    affiche(d.valeur())\n";
        let programme = parser_source(source);
        match &programme.fonctions[0].corps[0] {
            Instruction::Var { valeur: Expression::Dictionnaire(paires), .. } => {
                assert_eq!(paires.len(), 2);
            }
            autre => panic!("attendu un dictionnaire, trouve {:?}", autre),
        }
        assert_eq!(programme.fonctions[0].corps.len(), 4);
    }

    #[test]
    fn test_liste_typage_et_iteration() {
        let source = "fonc principal():\n    var l = liste()\n    ajoute(l, 1)\n    pour x dans l:\n        affiche(x)\n";
        let programme = parser_source(source);
        assert_eq!(programme.fonctions[0].corps.len(), 3);
        assert!(matches!(
            programme.fonctions[0].corps[2],
            Instruction::PourIn { ref var, .. } if var == "x"
        ));
    }

    #[test]
    fn test_modulo_egal() {
        let programme = parser_source("fonc principal():\n    var n = 17\n    n %= 5\n");
        assert!(matches!(
            &programme.fonctions[0].corps[1],
            Instruction::Affectation {
                valeur: Expression::Binaire {
                    op: OperateurBinaire::Modulo,
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn test_retour_et_tabulation() {
        let programme = parser_source("fonc principal():\n    affiche(retour() + tab())\n");
        assert!(matches!(
            &programme.fonctions[0].corps[0],
            Instruction::Affiche(Expression::Binaire { gauche, droite, .. })
                if matches!(gauche.as_ref(), Expression::RetourLigne)
                    && matches!(droite.as_ref(), Expression::Tabulation)
        ));
    }
}
