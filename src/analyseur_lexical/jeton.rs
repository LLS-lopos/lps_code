use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum TypeJeton {
    // Mots-clés
    Classe,
    Fonc,
    Var,
    Retour,
    Soi,
    Affiche,
    Saisie,
    SaisieNombre,
    Si,
    Sinon,
    Alors,
    TantQue,
    Pour,
    Dans,
    Quitter,
    Import,
    Importer,
    Tout,
    Dictionnaire,
    Vrai,
    Faux,
    Nulle,
    Tableau,
    Liste,
    Option,
    Resultat,
    Faible,
    Ajoute,
    Taille,
    Supprime,
    Tabulation,

    // Types
    Entier,
    Decimal,
    Texte,
    Booleen,
    Vide,

    // Identifiants & Littéraux
    Ident(String),
    LitEntier(i64),
    LitDecimal(f64),
    LitTexte(String),

    // Opérateurs
    Plus,
    Moins,
    Fois,
    Divise,
    Modulo,
    Egal,
    DoubleEgal,
    Different,
    PlusPetit,
    PlusGrand,
    PlusPetitEgal,
    PlusGrandEgal,
    Et,
    Ou,
    Non,
    PlusEgal,
    MoinsEgal,
    FoisEgal,
    DiviseEgal,
    ModuloEgal,

    // Délimiteurs
    ParentheseOuvrante,
    ParentheseFermante,
    AccoladeOuvrante,
    AccoladeFermante,
    CrochetOuvrant,
    CrochetFermant,
    Virgule,
    DeuxPoints,
    PointVirgule,
    Point,
    Fleche,

    // Indentation
    DebutBloc,
    FinBloc,

    // Spécial
    FinFichier,
}

#[derive(Debug, Clone)]
pub struct Jeton {
    pub type_: TypeJeton,
    pub ligne: usize,
    pub colonne: usize,
}

impl Jeton {
    pub fn nouveau(type_: TypeJeton, ligne: usize, colonne: usize) -> Self {
        Self {
            type_,
            ligne,
            colonne,
        }
    }
}

impl fmt::Display for Jeton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.type_)
    }
}
