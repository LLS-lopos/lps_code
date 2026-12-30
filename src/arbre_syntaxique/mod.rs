use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Entier,
    Decimal,
    Texte,
    Booleen,
    Vide,
    Classe(String),
    ClasseGenerique,
    Tableau(Box<Type>),
    Liste(Box<Type>),
    Dictionnaire(Box<Type>, Box<Type>),
    Option(Box<Type>),
    Resultat(Box<Type>, Box<Type>),
    Faible(Box<Type>),
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Entier => write!(f, "entier"),
            Type::Decimal => write!(f, "decimal"),
            Type::Texte => write!(f, "texte"),
            Type::Booleen => write!(f, "booleen"),
            Type::Vide => write!(f, "vide"),
            Type::Classe(nom) => write!(f, "{}", nom),
            Type::ClasseGenerique => write!(f, "classe"),
            Type::Tableau(interne) => write!(f, "{}[]", interne),
            Type::Liste(interne) => write!(f, "{}*", interne),
            Type::Dictionnaire(cle, valeur) => write!(f, "{}:{}*", cle, valeur),
            Type::Option(interne) => write!(f, "option({})", interne),
            Type::Resultat(succes, erreur) => write!(f, "resultat({}, {})", succes, erreur),
            Type::Faible(interne) => write!(f, "faible({})", interne),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Expression {
    LitEntier(i64),
    LitDecimal(f64),
    LitTexte(String),
    LitBooleen(bool),
    Nulle,
    Ident(String),
    Soi,
    Binaire {
        gauche: Box<Expression>,
        op: OperateurBinaire,
        droite: Box<Expression>,
    },
    Unaie {
        op: OperateurUnaie,
        operande: Box<Expression>,
    },
    Appel {
        appele: Box<Expression>,
        arguments: Vec<Expression>,
    },
    AppelRange(Vec<Expression>),
    AccesChamp {
        objet: Box<Expression>,
        champ: String,
    },
    Nouveau {
        classe: String,
        champs: Vec<(String, Expression)>,
    },
    Tableau(Vec<Expression>),
    TableauTyped(Box<Type>),
    AccesTableau {
        tableau: Box<Expression>,
        index: Box<Expression>,
    },
    Liste(Vec<Expression>),
    ListeTaille(Box<Expression>),
    ListeAjoute {
        liste: Box<Expression>,
        valeur: Box<Expression>,
    },
    ListeSupprime {
        liste: Box<Expression>,
        index: Box<Expression>,
    },
    RetourLigne,
    Tabulation,
    Dictionnaire(Vec<(Expression, Expression)>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum OperateurBinaire {
    Addition,
    Soustraction,
    Multiplication,
    Division,
    Modulo,
    Egal,
    Different,
    PlusPetit,
    PlusGrand,
    PlusPetitEgal,
    PlusGrandEgal,
    Et,
    Ou,
}

#[derive(Debug, Clone)]
pub enum OperateurUnaie {
    Negation,
    Non,
}

#[derive(Debug, Clone)]
pub enum Instruction {
    Var {
        nom: String,
        type_: Option<Type>,
        valeur: Expression,
    },
    Affectation {
        cible: Expression,
        valeur: Expression,
    },
    Retour(Expression),
    Expression(Expression),
    Si {
        condition: Expression,
        branche_alors: Vec<Instruction>,
        branches_sinon: Vec<(Expression, Vec<Instruction>)>,
        branche_alors_defaut: Option<Vec<Instruction>>,
    },
    TantQue {
        condition: Expression,
        corps: Vec<Instruction>,
    },
    PourRange {
        var: String,
        debut: Box<Expression>,
        fin: Box<Expression>,
        pas: Box<Expression>,
        corps: Vec<Instruction>,
    },
    PourIn {
        var: String,
        iterable: Box<Expression>,
        corps: Vec<Instruction>,
    },
    Quitter,
    Affiche(Expression),
    Saisie {
        nom: String,
        type_: Option<Type>,
        prompt: String,
        est_nombre: bool,
    },
}

#[derive(Debug, Clone)]
pub struct Champ {
    pub nom: String,
    pub type_: Type,
}

#[derive(Debug, Clone)]
pub struct Methode {
    pub nom: String,
    pub parametres: Vec<(String, Type)>,
    pub type_retour: Type,
    pub corps: Vec<Instruction>,
    pub ligne_declaration: usize,
    pub colonne_declaration: usize,
}

#[derive(Debug, Clone)]
pub struct Classe {
    pub nom: String,
    pub champs: Vec<Champ>,
    pub methodes: Vec<Methode>,
}

#[derive(Debug, Clone)]
pub struct Fonction {
    pub nom: String,
    pub parametres: Vec<(String, Type)>,
    pub type_retour: Type,
    pub corps: Vec<Instruction>,
    pub ligne_declaration: usize,
    pub colonne_declaration: usize,
}

#[derive(Debug, Clone)]
pub struct Import {
    pub module: String,
    pub symboles: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Programme {
    pub imports: Vec<Import>,
    pub classes: Vec<Classe>,
    pub fonctions: Vec<Fonction>,
}
