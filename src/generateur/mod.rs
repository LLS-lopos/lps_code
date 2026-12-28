use crate::arbre_syntaxique::Programme;

pub trait Generateur {
    fn generer(&mut self, programme: &Programme) -> Result<String, String>;
}
