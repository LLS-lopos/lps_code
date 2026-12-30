mod jeton;

pub use jeton::{Jeton, TypeJeton};

pub struct AnalyseurLexical {
    source: String,
    position: usize,
    ligne: usize,
    colonne: usize,
    indentations: Vec<usize>,
    en_debut_ligne: bool,
}

impl AnalyseurLexical {
    pub fn nouveau(source: &str) -> Self {
        Self {
            source: source.to_string(),
            position: 0,
            ligne: 1,
            colonne: 1,
            indentations: vec![0],
            en_debut_ligne: true,
        }
    }

    pub fn analyser(&mut self) -> Result<Vec<Jeton>, String> {
        let mut jetons = Vec::new();

        loop {
            if self.en_debut_ligne && self.position < self.source.len() {
                let indent = self.lire_indentation();

                if self.position >= self.source.len() {
                    break;
                }

                let niveau_actuel = *self.indentations.last().unwrap();

                if indent > niveau_actuel {
                    jetons.push(Jeton::nouveau(
                        TypeJeton::DebutBloc,
                        self.ligne,
                        self.colonne,
                    ));
                    self.indentations.push(indent);
                } else if indent < niveau_actuel {
                    while indent < *self.indentations.last().unwrap() {
                        self.indentations.pop();
                        jetons.push(Jeton::nouveau(TypeJeton::FinBloc, self.ligne, self.colonne));
                    }
                }
                self.en_debut_ligne = false;
            }

            if self.position >= self.source.len() {
                break;
            }

            self.sauter_espaces_en_ligne();

            if self.position >= self.source.len() {
                break;
            }

            let car = self.regarder();
            match car {
                Some('\n') => {
                    self.avancer();
                    self.en_debut_ligne = true;
                    continue;
                }
                Some(c) if c.is_alphabetic() || c == '_' => {
                    jetons.push(self.lire_ident());
                }
                Some(c) if c.is_ascii_digit() => {
                    jetons.push(self.lire_nombre());
                }
                Some('"') => {
                    jetons.push(self.lire_texte());
                }
                Some('+') => {
                    self.avancer();
                    if self.correspond_a('=') {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::PlusEgal,
                            self.ligne,
                            self.colonne,
                        ));
                    } else {
                        jetons.push(Jeton::nouveau(TypeJeton::Plus, self.ligne, self.colonne));
                    }
                }
                Some('-') => {
                    self.avancer();
                    if self.correspond_a('>') {
                        jetons.push(Jeton::nouveau(TypeJeton::Fleche, self.ligne, self.colonne));
                    } else if self.correspond_a('=') {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::MoinsEgal,
                            self.ligne,
                            self.colonne,
                        ));
                    } else {
                        jetons.push(Jeton::nouveau(TypeJeton::Moins, self.ligne, self.colonne));
                    }
                }
                Some('*') => {
                    self.avancer();
                    if self.correspond_a('=') {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::FoisEgal,
                            self.ligne,
                            self.colonne,
                        ));
                    } else {
                        jetons.push(Jeton::nouveau(TypeJeton::Fois, self.ligne, self.colonne));
                    }
                }
                Some('/') => {
                    self.avancer();
                    if self.correspond_a('/') {
                        self.sauter_commentaire_ligne();
                        continue;
                    }
                    if self.correspond_a('*') {
                        self.sauter_commentaire_bloc();
                        continue;
                    }
                    if self.correspond_a('=') {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::DiviseEgal,
                            self.ligne,
                            self.colonne,
                        ));
                    } else {
                        jetons.push(Jeton::nouveau(TypeJeton::Divise, self.ligne, self.colonne));
                    }
                }
                Some('%') => {
                    self.avancer();
                    if self.correspond_a('=') {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::ModuloEgal,
                            self.ligne,
                            self.colonne,
                        ));
                    } else {
                        jetons.push(Jeton::nouveau(TypeJeton::Modulo, self.ligne, self.colonne));
                    }
                }
                Some('=') => {
                    self.avancer();
                    if self.correspond_a('=') {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::DoubleEgal,
                            self.ligne,
                            self.colonne,
                        ));
                    } else {
                        jetons.push(Jeton::nouveau(TypeJeton::Egal, self.ligne, self.colonne));
                    }
                }
                Some('!') => {
                    self.avancer();
                    if self.correspond_a('=') {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::Different,
                            self.ligne,
                            self.colonne,
                        ));
                    } else {
                        jetons.push(Jeton::nouveau(TypeJeton::Non, self.ligne, self.colonne));
                    }
                }
                Some('<') => {
                    self.avancer();
                    if self.correspond_a('=') {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::PlusPetitEgal,
                            self.ligne,
                            self.colonne,
                        ));
                    } else {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::PlusPetit,
                            self.ligne,
                            self.colonne,
                        ));
                    }
                }
                Some('>') => {
                    self.avancer();
                    if self.correspond_a('=') {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::PlusGrandEgal,
                            self.ligne,
                            self.colonne,
                        ));
                    } else {
                        jetons.push(Jeton::nouveau(
                            TypeJeton::PlusGrand,
                            self.ligne,
                            self.colonne,
                        ));
                    }
                }
                Some('&') => {
                    let ligne = self.ligne;
                    let colonne = self.colonne;
                    self.avancer();
                    if self.correspond_a('&') {
                        jetons.push(Jeton::nouveau(TypeJeton::Et, self.ligne, self.colonne));
                    } else {
                        return Err(format!(
                            "Caractère inattendu '&' à la ligne {}, colonne {}",
                            ligne, colonne
                        ));
                    }
                }
                Some('|') => {
                    let ligne = self.ligne;
                    let colonne = self.colonne;
                    self.avancer();
                    if self.correspond_a('|') {
                        jetons.push(Jeton::nouveau(TypeJeton::Ou, self.ligne, self.colonne));
                    } else {
                        return Err(format!(
                            "Caractère inattendu '|' à la ligne {}, colonne {}",
                            ligne, colonne
                        ));
                    }
                }
                Some('(') => {
                    self.avancer();
                    jetons.push(Jeton::nouveau(
                        TypeJeton::ParentheseOuvrante,
                        self.ligne,
                        self.colonne,
                    ));
                }
                Some(')') => {
                    self.avancer();
                    jetons.push(Jeton::nouveau(
                        TypeJeton::ParentheseFermante,
                        self.ligne,
                        self.colonne,
                    ));
                }
                Some('{') => {
                    self.avancer();
                    jetons.push(Jeton::nouveau(
                        TypeJeton::AccoladeOuvrante,
                        self.ligne,
                        self.colonne,
                    ));
                }
                Some('}') => {
                    self.avancer();
                    jetons.push(Jeton::nouveau(
                        TypeJeton::AccoladeFermante,
                        self.ligne,
                        self.colonne,
                    ));
                }
                Some('[') => {
                    self.avancer();
                    jetons.push(Jeton::nouveau(
                        TypeJeton::CrochetOuvrant,
                        self.ligne,
                        self.colonne,
                    ));
                }
                Some(']') => {
                    self.avancer();
                    jetons.push(Jeton::nouveau(
                        TypeJeton::CrochetFermant,
                        self.ligne,
                        self.colonne,
                    ));
                }
                Some(',') => {
                    self.avancer();
                    jetons.push(Jeton::nouveau(TypeJeton::Virgule, self.ligne, self.colonne));
                }
                Some(':') => {
                    self.avancer();
                    jetons.push(Jeton::nouveau(
                        TypeJeton::DeuxPoints,
                        self.ligne,
                        self.colonne,
                    ));
                }
                Some(';') => {
                    self.avancer();
                    jetons.push(Jeton::nouveau(
                        TypeJeton::PointVirgule,
                        self.ligne,
                        self.colonne,
                    ));
                }
                Some('.') => {
                    self.avancer();
                    jetons.push(Jeton::nouveau(TypeJeton::Point, self.ligne, self.colonne));
                }
                Some('#') => {
                    self.sauter_commentaire_ligne();
                    continue;
                }
                Some(c) => {
                    return Err(format!(
                        "Caractère inattendu '{}' à la ligne {}, colonne {}",
                        c, self.ligne, self.colonne
                    ));
                }
                None => break,
            }
        }

        while self.indentations.len() > 1 {
            self.indentations.pop();
            jetons.push(Jeton::nouveau(TypeJeton::FinBloc, self.ligne, self.colonne));
        }

        jetons.push(Jeton::nouveau(
            TypeJeton::FinFichier,
            self.ligne,
            self.colonne,
        ));
        Ok(jetons)
    }

    fn lire_indentation(&mut self) -> usize {
        let mut count = 0;
        let mut pos_temp = self.position;
        let mut lignes_sautees = 0;

        loop {
            if pos_temp >= self.source.len() {
                break;
            }
            match self.source[pos_temp..].chars().next() {
                Some(' ') => {
                    count += 1;
                    pos_temp += 1;
                }
                Some('\t') => {
                    count += 4;
                    pos_temp += 1;
                }
                Some('\r') => {
                    pos_temp += 1;
                }
                Some('\n') => {
                    pos_temp += 1;
                    count = 0;
                    lignes_sautees += 1;
                }
                Some('#') => {
                    while pos_temp < self.source.len() {
                        let Some(c) = self.source[pos_temp..].chars().next() else {
                            break;
                        };
                        if c == '\n' {
                            break;
                        }
                        pos_temp += c.len_utf8();
                    }
                    if pos_temp < self.source.len() {
                        pos_temp += 1;
                        lignes_sautees += 1;
                    }
                    count = 0;
                }
                _ => break,
            }
        }

        self.position = pos_temp;
        self.ligne += lignes_sautees;
        self.colonne = count + 1;
        count
    }

    fn sauter_espaces_en_ligne(&mut self) {
        while self.position < self.source.len() {
            match self.source[self.position..].chars().next() {
                Some(' ') | Some('\t') | Some('\r') => {
                    self.avancer();
                }
                _ => break,
            }
        }
    }

    fn regarder(&self) -> Option<char> {
        self.source[self.position..].chars().next()
    }

    fn avancer(&mut self) -> Option<char> {
        let car = self.source[self.position..].chars().next();
        if let Some(c) = car {
            self.position += c.len_utf8();
            if c == '\n' {
                self.ligne += 1;
                self.colonne = 1;
            } else {
                self.colonne += 1;
            }
        }
        car
    }

    fn correspond_a(&mut self, attendu: char) -> bool {
        if self.source[self.position..].chars().next() == Some(attendu) {
            self.avancer();
            return true;
        }
        false
    }

    fn sauter_commentaire_ligne(&mut self) {
        while let Some(c) = self.regarder() {
            if c == '\n' {
                break;
            }
            self.avancer();
        }
    }

    fn sauter_commentaire_bloc(&mut self) {
        let mut profondeur = 1;
        while profondeur > 0 {
            match self.regarder() {
                None => break,
                Some('*') => {
                    self.avancer();
                    if self.correspond_a('/') {
                        profondeur -= 1;
                    }
                }
                Some('/') => {
                    self.avancer();
                    if self.correspond_a('*') {
                        profondeur += 1;
                    }
                }
                Some(_) => {
                    self.avancer();
                }
            }
        }
    }

    fn lire_ident(&mut self) -> Jeton {
        let colonne_depart = self.colonne;
        let mut ident = String::new();

        while let Some(c) = self.regarder() {
            if c.is_alphanumeric() || c == '_' {
                ident.push(c);
                self.avancer();
            } else {
                break;
            }
        }

        let type_ = match ident.as_str() {
            "classe" => TypeJeton::Classe,
            "fonc" => TypeJeton::Fonc,
            "var" => TypeJeton::Var,
            "retour" => TypeJeton::Retour,
            "soi" => TypeJeton::Soi,
            "affiche" => TypeJeton::Affiche,
            "saisie" => TypeJeton::Saisie,
            "saisie_nombre" => TypeJeton::SaisieNombre,
            "si" => TypeJeton::Si,
            "sinon" => TypeJeton::Sinon,
            "alors" => TypeJeton::Alors,
            "tantque" => TypeJeton::TantQue,
            "pour" => TypeJeton::Pour,
            "dans" => TypeJeton::Dans,
            "quitter" => TypeJeton::Quitter,
            "import" => TypeJeton::Import,
            "importer" => TypeJeton::Importer,
            "_all" => TypeJeton::Tout,
            "dictionnaire" => TypeJeton::Dictionnaire,
            "tableau" => TypeJeton::Tableau,
            "liste" => TypeJeton::Liste,
            "option" => TypeJeton::Option,
            "resultat" => TypeJeton::Resultat,
            "faible" => TypeJeton::Faible,
            "tab" => TypeJeton::Tabulation,
            "ajoute" => TypeJeton::Ajoute,
            "taille" => TypeJeton::Taille,
            "supprime" => TypeJeton::Supprime,
            "et" => TypeJeton::Et,
            "ou" => TypeJeton::Ou,
            "non" => TypeJeton::Non,
            "est" => TypeJeton::DoubleEgal,
            "nestpas" => TypeJeton::Different,
            "vrai" => TypeJeton::Vrai,
            "faux" => TypeJeton::Faux,
            "nulle" => TypeJeton::Nulle,
            "entier" => TypeJeton::Entier,
            "decimal" => TypeJeton::Decimal,
            "texte" => TypeJeton::Texte,
            "booleen" => TypeJeton::Booleen,
            "vide" => TypeJeton::Vide,
            _ => TypeJeton::Ident(ident),
        };

        Jeton::nouveau(type_, self.ligne, colonne_depart)
    }

    fn lire_nombre(&mut self) -> Jeton {
        let colonne_depart = self.colonne;
        let mut nombre = String::new();
        let mut est_decimal = false;

        while let Some(c) = self.regarder() {
            if c.is_ascii_digit() {
                nombre.push(c);
                self.avancer();
            } else if c == '.' && !est_decimal {
                est_decimal = true;
                nombre.push(c);
                self.avancer();
            } else {
                break;
            }
        }

        if est_decimal {
            Jeton::nouveau(
                TypeJeton::LitDecimal(nombre.parse().unwrap()),
                self.ligne,
                colonne_depart,
            )
        } else {
            Jeton::nouveau(
                TypeJeton::LitEntier(nombre.parse().unwrap()),
                self.ligne,
                colonne_depart,
            )
        }
    }

    fn lire_texte(&mut self) -> Jeton {
        let colonne_depart = self.colonne;
        self.avancer();
        let mut texte = String::new();

        while let Some(c) = self.regarder() {
            if c == '"' {
                self.avancer();
                return Jeton::nouveau(TypeJeton::LitTexte(texte), self.ligne, colonne_depart);
            } else if c == '\\' {
                self.avancer();
                match self.regarder() {
                    Some('n') => {
                        texte.push('\n');
                        self.avancer();
                    }
                    Some('t') => {
                        texte.push('\t');
                        self.avancer();
                    }
                    Some('\\') => {
                        texte.push('\\');
                        self.avancer();
                    }
                    Some('"') => {
                        texte.push('"');
                        self.avancer();
                    }
                    _ => {}
                }
            } else {
                texte.push(c);
                self.avancer();
            }
        }

        Jeton::nouveau(TypeJeton::LitTexte(texte), self.ligne, colonne_depart)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_expression_simple() {
        let mut lexer = AnalyseurLexical::nouveau("var x = 5 + 3");
        let jetons = lexer.analyser().unwrap();

        assert_eq!(jetons[0].type_, TypeJeton::Var);
        assert_eq!(jetons[1].type_, TypeJeton::Ident("x".to_string()));
        assert_eq!(jetons[2].type_, TypeJeton::Egal);
        assert_eq!(jetons[3].type_, TypeJeton::LitEntier(5));
        assert_eq!(jetons[4].type_, TypeJeton::Plus);
        assert_eq!(jetons[5].type_, TypeJeton::LitEntier(3));
    }

    #[test]
    fn test_indentation() {
        let source = "fonc test():\n    var x = 5\n    si (x > 3):\n        affiche(x)\n";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();

        assert!(jetons.iter().any(|j| j.type_ == TypeJeton::DebutBloc));
        assert!(jetons.iter().any(|j| j.type_ == TypeJeton::FinBloc));
    }

    #[test]
    fn test_lignes_vides() {
        let source = "fonc test():\n    var x = 5\n\n    var y = 10\n";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();

        assert!(jetons.iter().any(|j| j.type_ == TypeJeton::Var));
    }

    #[test]
    fn test_definition_classe() {
        let source = "classe Personne:\n    nom: (texte)\n\n    fonc saluer() -> (texte):\n        retour \"bonjour \" + soi.nom\n";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();

        assert_eq!(jetons[0].type_, TypeJeton::Classe);
        assert_eq!(jetons[1].type_, TypeJeton::Ident("Personne".to_string()));
        assert!(jetons.iter().any(|j| j.type_ == TypeJeton::Fonc));
        assert!(jetons.iter().any(|j| j.type_ == TypeJeton::Fleche));
        assert!(jetons.iter().any(|j| j.type_ == TypeJeton::Retour));
    }

    #[test]
    fn test_operateurs_composes() {
        let source = "x += 5\ny -= 3\nz *= 2\na /= 4";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();

        assert!(jetons.iter().any(|j| j.type_ == TypeJeton::PlusEgal));
        assert!(jetons.iter().any(|j| j.type_ == TypeJeton::MoinsEgal));
        assert!(jetons.iter().any(|j| j.type_ == TypeJeton::FoisEgal));
    }

    #[test]
    fn test_division() {
        let source = "a / b";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();

        assert_eq!(jetons[0].type_, TypeJeton::Ident("a".to_string()));
        assert_eq!(jetons[1].type_, TypeJeton::Divise);
        assert_eq!(jetons[2].type_, TypeJeton::Ident("b".to_string()));
    }

    #[test]
    fn test_mots_cles_import_importer() {
        let source = "dans \"mon fichier\" importer _all";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();

        assert_eq!(jetons[0].type_, TypeJeton::Dans);
        assert_eq!(jetons[1].type_, TypeJeton::LitTexte("mon fichier".to_string()));
        assert_eq!(jetons[2].type_, TypeJeton::Importer);
        assert_eq!(jetons[3].type_, TypeJeton::Tout);
    }

    #[test]
    fn test_commentaire_utf8() {
        let source = "# Commentaire accentue : éàü\nfonc principal():\n    affiche(1)\n";
        let jetons = AnalyseurLexical::nouveau(source).analyser().unwrap();
        assert_eq!(jetons[0].type_, TypeJeton::Fonc);
    }

    #[test]
    fn test_mot_cle_non() {
        let jetons = AnalyseurLexical::nouveau("non vrai").analyser().unwrap();
        assert_eq!(jetons[0].type_, TypeJeton::Non);
        assert_eq!(jetons[1].type_, TypeJeton::Vrai);
    }
}
