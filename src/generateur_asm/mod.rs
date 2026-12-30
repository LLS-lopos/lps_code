use crate::analyse_semantique::{self, EnvironnementTypes};
use crate::arbre_syntaxique::*;
use crate::generateur::Generateur;
use std::collections::HashMap;

mod plateforme;
mod runtime;

pub use plateforme::Plateforme;

const REGISTRES_ARG: [&str; 6] = ["rdi", "rsi", "rdx", "rcx", "r8", "r9"];

#[derive(Debug, Clone)]
struct Signature {
    parametres: usize,
}

pub struct GenerateurAsm {
    code: String,
    donnees: String,
    chaines: Vec<(String, String)>,
    env: EnvironnementTypes,
    types_listes: HashMap<String, String>,
    classes: HashMap<String, Vec<Champ>>,
    signatures: HashMap<String, Signature>,
    offsets: HashMap<String, usize>,
    classe_courante: Option<String>,
    return_label: String,
    break_labels: Vec<String>,
    continue_labels: Vec<String>,
    compteur: usize,
    prochain_offset: usize,
    managed_options: Vec<usize>,
    plateforme: Plateforme,
}

impl GenerateurAsm {
    #[allow(dead_code)]
    pub fn nouveau() -> Self {
        Self::avec_plateforme(Plateforme::hote())
    }

    pub fn avec_plateforme(plateforme: Plateforme) -> Self {
        Self {
            code: String::new(),
            donnees: String::new(),
            chaines: Vec::new(),
            env: EnvironnementTypes::nouveau(),
            types_listes: HashMap::new(),
            classes: HashMap::new(),
            signatures: HashMap::new(),
            offsets: HashMap::new(),
            classe_courante: None,
            return_label: String::new(),
            break_labels: Vec::new(),
            continue_labels: Vec::new(),
            compteur: 0,
            prochain_offset: 0,
            managed_options: Vec::new(),
            plateforme,
        }
    }

    fn label(&mut self, prefixe: &str) -> String {
        self.compteur += 1;
        format!(".L_{}_{}", prefixe, self.compteur)
    }

    fn est_constructeur_option(expr: &Expression) -> bool {
        matches!(
            expr,
            Expression::Appel { appele, .. }
                if matches!(
                    appele.as_ref(),
                    Expression::Ident(nom)
                        if matches!(nom.as_str(), "option_vide" | "option_valeur" | "succes" | "echec")
                )
        )
    }

    fn ligne(&mut self, texte: &str) {
        self.code.push_str(texte);
        self.code.push('\n');
    }

    fn push_reg(&mut self, reg: &str) {
        self.ligne("    sub r12, 8");
        self.ligne(&format!("    mov [r12], {}", reg));
    }

    fn pop_reg(&mut self, reg: &str) {
        self.ligne(&format!("    mov {}, [r12]", reg));
        self.ligne("    add r12, 8");
    }

    fn reserver_slot(&mut self, nom: &str) -> usize {
        self.prochain_offset += 8;
        let offset = self.prochain_offset;
        self.offsets.insert(nom.to_string(), offset);
        offset
    }

    fn offset_de(&self, nom: &str) -> Result<usize, String> {
        self.offsets
            .get(nom)
            .copied()
            .ok_or_else(|| format!("Variable '{}' inconnue", nom))
    }

    fn noter_liste(&mut self, nom: &str, type_elem: String) {
        if self.types_listes.get(nom).map_or(true, |t| t == "void*") {
            self.types_listes.insert(nom.to_string(), type_elem.clone());
            self.env.types_listes.insert(nom.to_string(), type_elem);
        }
    }

    fn type_liste(&self, expr: &Expression) -> String {
        match expr {
            Expression::Liste(elems) => elems
                .first()
                .map(|e| self.env.inferer_type(e))
                .unwrap_or_else(|| "int".to_string()),
            Expression::Ident(nom) => self
                .types_listes
                .get(nom)
                .filter(|t| t.as_str() != "void*")
                .cloned()
                .unwrap_or_else(|| "int".to_string()),
            _ => "int".to_string(),
        }
    }

    fn chaine_litterale(&mut self, valeur: &str) -> String {
        let label = self.label("str");
        let mut echappe = String::new();
        for c in valeur.chars() {
            match c {
                '\\' => echappe.push_str("\\\\"),
                '"' => echappe.push_str("\\\""),
                '\n' => echappe.push_str("\\n"),
                '\r' => echappe.push_str("\\r"),
                '\t' => echappe.push_str("\\t"),
                _ => echappe.push(c),
            }
        }
        self.chaines.push((label.clone(), echappe));
        label
    }

    fn offset_champ(&self, classe: &str, champ: &str) -> Result<usize, String> {
        let champs = self
            .classes
            .get(classe)
            .ok_or_else(|| format!("Classe '{}' inconnue", classe))?;
        for (i, c) in champs.iter().enumerate() {
            if c.nom == champ {
                return Ok(i * 8);
            }
        }
        Err(format!(
            "Champ '{}' inconnu dans la classe '{}'",
            champ, classe
        ))
    }

    fn classe_courante_ast(&self) -> Option<Classe> {
        self.classe_courante.as_deref().and_then(|nom| {
            self.classes.get(nom).map(|champs| Classe {
                nom: nom.to_string(),
                champs: champs.clone(),
                methodes: Vec::new(),
            })
        })
    }

    fn reserver_slots_inst(&mut self, instructions: &[Instruction]) {
        for inst in instructions {
            match inst {
                Instruction::Var { nom, .. } | Instruction::Saisie { nom, .. } => {
                    if !self.offsets.contains_key(nom) {
                        self.reserver_slot(nom);
                    }
                }
                Instruction::PourRange { var, corps, .. } => {
                    if !self.offsets.contains_key(var) {
                        self.reserver_slot(var);
                    }
                    self.reserver_slots_inst(corps);
                }
                Instruction::PourIn { var, corps, .. } => {
                    if !self.offsets.contains_key(var) {
                        self.reserver_slot(var);
                    }
                    for suffixe in ["idx", "liste"] {
                        let aux = format!("_{}_{}", suffixe, var);
                        if !self.offsets.contains_key(&aux) {
                            self.reserver_slot(&aux);
                        }
                    }
                    self.reserver_slots_inst(corps);
                }
                Instruction::Si {
                    branche_alors,
                    branches_sinon,
                    branche_alors_defaut,
                    ..
                } => {
                    self.reserver_slots_inst(branche_alors);
                    for (_, corps) in branches_sinon {
                        self.reserver_slots_inst(corps);
                    }
                    if let Some(defaut) = branche_alors_defaut {
                        self.reserver_slots_inst(defaut);
                    }
                }
                Instruction::TantQue { corps, .. } => self.reserver_slots_inst(corps),
                _ => {}
            }
        }
    }

    fn generer_fonction(
        &mut self,
        nom: &str,
        parametres: &[(String, Type)],
        corps: &[Instruction],
        classe: Option<&Classe>,
    ) -> Result<(), String> {
        self.env.effacer_locaux();
        self.types_listes.clear();
        self.offsets.clear();
        self.prochain_offset = 0;
        self.managed_options.clear();
        self.classe_courante = classe.map(|c| c.nom.clone());
        self.break_labels.clear();
        self.continue_labels.clear();
        self.return_label = self.label("ret");

        let mut params: Vec<(String, String)> = Vec::new();
        if let Some(c) = classe {
            self.reserver_slot("soi");
            self.env.types_vars.insert("soi".to_string(), c.nom.clone());
            params.push(("soi".to_string(), c.nom.clone()));
        }
        for (p, t) in parametres {
            self.reserver_slot(p);
            let tc = analyse_semantique::type_vers_cible(t);
            self.env.types_vars.insert(p.clone(), tc);
            params.push((p.clone(), analyse_semantique::type_vers_cible(t)));
        }
        self.reserver_slots_inst(corps);
        for inst in corps {
            self.env.collecter_types_inst(inst);
        }

        let frame = ((self.prochain_offset + 15) / 16) * 16;
        self.code.push_str(&format!("{}:\n", nom));
        self.ligne("    push rbp");
        self.ligne("    mov rbp, rsp");
        if frame > 0 {
            self.ligne(&format!("    sub rsp, {}", frame));
        }
        for (i, (p, _)) in params.iter().enumerate() {
            let offset = self.offsets[p];
            if i < REGISTRES_ARG.len() {
                self.ligne(&format!("    mov [rbp-{}], {}", offset, REGISTRES_ARG[i]));
            } else {
                let offset_appel = 16 + (i - REGISTRES_ARG.len()) * 8;
                self.ligne(&format!(
                    "    mov rax, [rbp+{}]\n    mov [rbp-{}], rax",
                    offset_appel, offset
                ));
            }
        }
        let decalage_classe = usize::from(classe.is_some());
        for (i, (_, type_)) in parametres.iter().enumerate() {
            if matches!(type_, Type::Option(_) | Type::Resultat(_, _)) {
                let nom = &params[i + decalage_classe].0;
                let offset = self.offsets[nom];
                self.managed_options.push(offset);
                self.ligne(&format!(
                    "    mov rdi, [rbp-{}]\n    call rt_option_retenir",
                    offset
                ));
            }
        }
        for inst in corps {
            self.generer_instruction(inst)?;
        }
        self.ligne("    xor eax, eax");
        self.ligne(&format!("{}:", self.return_label));
        let managed_options = self.managed_options.clone();
        for offset in managed_options {
            self.ligne(&format!(
                "    mov rdi, [rbp-{}]\n    call rt_option_liberer",
                offset
            ));
        }
        self.ligne("    mov rsp, rbp");
        self.ligne("    pop rbp");
        self.ligne("    ret");
        Ok(())
    }

    fn generer_conversion_texte(&mut self, expr: &Expression) -> Result<(), String> {
        self.evaluer(expr)?;
        let type_ = self.env.inferer_type(expr);
        match type_.as_str() {
            "int" => self.ligne("    mov rdi, rax\n    call rt_i64_to_cstr"),
            "double" => self.ligne("    mov rdi, rax\n    call rt_f64_to_cstr"),
            _ => {}
        }
        Ok(())
    }

    fn evaluer_appel(&mut self, expr: &Expression) -> Result<(), String> {
        let Expression::Appel { appele, arguments } = expr else {
            return Err("Appel non supporte".to_string());
        };
        if let Some((nom_dict, cle)) = self.env.dict_cle_appel(expr) {
            let offset = self.offset_de(&nom_dict)?;
            self.ligne(&format!("    mov rax, [rbp-{}]", offset));
            self.push_reg("rax");
            self.evaluer(&cle)?;
            self.pop_reg("rdi");
            self.ligne("    mov rsi, rax");
            self.ligne("    call rt_dict_get");
            return Ok(());
        }
        if arguments.is_empty() {
            if let Expression::AccesChamp { objet, champ } = appele.as_ref() {
                if champ == "valeur" {
                    if let Expression::Ident(nom) = objet.as_ref() {
                        if self.env.types_dicts.contains_key(nom) {
                            let offset = self.offset_de(nom)?;
                            self.ligne(&format!("    mov rdi, [rbp-{}]", offset));
                            self.ligne("    call rt_dict_valeurs");
                            return Ok(());
                        }
                    }
                }
            }
        }

        let (nom_fonction, args): (String, Vec<Expression>) =
            if let Expression::AccesChamp { objet, champ } = appele.as_ref() {
                let classe = self
                    .env
                    .classe_de_expr(objet, self.classe_courante_ast().as_ref())?;
                let mut liste = vec![objet.as_ref().clone()];
                liste.extend(arguments.iter().cloned());
                (format!("{}_{}", classe.trim_end_matches('*'), champ), liste)
            } else if let Expression::Ident(nom) = appele.as_ref() {
                (nom.clone(), arguments.clone())
            } else {
                return Err("Appel non supporte".to_string());
            };

        match (nom_fonction.as_str(), args.len()) {
            ("option_vide", 0) => {
                self.ligne("    call rt_option_vide");
                return Ok(());
            }
            ("option_valeur", 1) | ("succes", 1) => {
                self.evaluer(&args[0])?;
                self.ligne("    mov rdi, rax\n    call rt_option_valeur");
                return Ok(());
            }
            ("echec", 1) => {
                self.evaluer(&args[0])?;
                self.ligne("    mov rdi, rax\n    call rt_resultat_echec");
                return Ok(());
            }
            ("option_est_present", 1) | ("resultat_est_succes", 1) => {
                self.evaluer(&args[0])?;
                self.ligne("    mov rdi, rax\n    call rt_option_est_present");
                return Ok(());
            }
            ("faible_ref", 1) => {
                self.evaluer(&args[0])?;
                return Ok(());
            }
            ("option_lire_entier", 1) | ("resultat_lire_entier", 1) => {
                self.evaluer(&args[0])?;
                self.ligne("    mov rdi, rax\n    call rt_option_lire_entier");
                return Ok(());
            }
            ("option_lire_decimal", 1) | ("resultat_lire_decimal", 1) => {
                self.evaluer(&args[0])?;
                self.ligne("    mov rdi, rax\n    call rt_option_lire_decimal");
                return Ok(());
            }
            ("option_lire_texte", 1) | ("resultat_lire_texte", 1) => {
                self.evaluer(&args[0])?;
                self.ligne("    mov rdi, rax\n    call rt_option_lire_texte");
                return Ok(());
            }
            ("dictionnaire", 0) => {
                self.ligne("    call rt_dict_creer");
                return Ok(());
            }
            ("liste", 0) => {
                self.ligne("    call rt_liste_creer");
                return Ok(());
            }
            ("taille", 1) => {
                self.evaluer(&args[0])?;
                self.ligne("    mov rdi, rax\n    call rt_liste_taille");
                return Ok(());
            }
            ("ajoute", 2) => {
                if let Expression::Ident(nom) = &args[0] {
                    let type_val = self.env.inferer_type(&args[1]);
                    self.noter_liste(nom, type_val);
                }
                self.evaluer(&args[0])?;
                self.push_reg("rax");
                self.evaluer(&args[1])?;
                self.pop_reg("rdi");
                self.ligne("    mov rsi, rax\n    call rt_liste_ajoute\n    xor eax, eax");
                return Ok(());
            }
            ("supprime", 2) => {
                self.evaluer(&args[0])?;
                self.push_reg("rax");
                self.evaluer(&args[1])?;
                self.pop_reg("rdi");
                self.ligne("    mov rsi, rax\n    call rt_liste_supprime\n    xor eax, eax");
                return Ok(());
            }
            _ => {}
        }

        if let Some(sig) = self.signatures.get(&nom_fonction) {
            if sig.parametres != args.len() {
                return Err(format!(
                    "Appel '{}' avec {} arguments, {} attendus",
                    nom_fonction,
                    args.len(),
                    sig.parametres
                ));
            }
        } else {
            return Err(format!("Fonction '{}' inconnue", nom_fonction));
        }

        for arg in &args {
            self.evaluer(arg)?;
            self.push_reg("rax");
        }
        let arguments_pile = args.len().saturating_sub(REGISTRES_ARG.len());
        let alignement = arguments_pile % 2;
        if arguments_pile > 0 {
            self.ligne(&format!(
                "    sub rsp, {}",
                (arguments_pile + alignement) * 8
            ));
        }
        for i in (0..args.len()).rev() {
            if i < REGISTRES_ARG.len() {
                self.pop_reg(REGISTRES_ARG[i]);
            } else {
                let offset = (i - REGISTRES_ARG.len()) * 8;
                self.ligne(&format!(
                    "    mov rax, [r12]\n    add r12, 8\n    mov [rsp+{}], rax",
                    offset
                ));
            }
        }
        self.ligne(&format!("    call {}", nom_fonction));
        if arguments_pile > 0 {
            self.ligne(&format!(
                "    add rsp, {}",
                (arguments_pile + alignement) * 8
            ));
        }
        Ok(())
    }

    fn evaluer(&mut self, expr: &Expression) -> Result<(), String> {
        match expr {
            Expression::LitEntier(v) => self.ligne(&format!("    mov rax, {}", v)),
            Expression::LitDecimal(v) => self.ligne(&format!("    mov rax, {}", v.to_bits() as i64)),
            Expression::LitBooleen(v) => {
                self.ligne(&format!("    mov rax, {}", if *v { 1 } else { 0 }))
            }
            Expression::LitTexte(v) => {
                let label = self.chaine_litterale(v);
                self.ligne(&format!("    lea rax, [rip+{}]", label));
            }
            Expression::Nulle => self.ligne("    xor eax, eax"),
            Expression::Ident(nom) => {
                let offset = self.offset_de(nom)?;
                self.ligne(&format!("    mov rax, [rbp-{}]", offset));
            }
            Expression::Soi => {
                let offset = self.offset_de("soi")?;
                self.ligne(&format!("    mov rax, [rbp-{}]", offset));
            }
            Expression::RetourLigne => {
                let label = self.chaine_litterale("\n");
                self.ligne(&format!("    lea rax, [rip+{}]", label));
            }
            Expression::Tabulation => {
                let label = self.chaine_litterale("\t");
                self.ligne(&format!("    lea rax, [rip+{}]", label));
            }
            Expression::Binaire { gauche, op, droite } => {
                if *op == OperateurBinaire::Addition {
                    let tg = self.env.inferer_type(gauche);
                    let td = self.env.inferer_type(droite);
                    if tg == "char*" || td == "char*" {
                        self.generer_conversion_texte(gauche)?;
                        self.push_reg("rax");
                        self.generer_conversion_texte(droite)?;
                        self.pop_reg("rsi");
                        self.ligne("    mov rdi, rsi");
                        self.ligne("    mov rsi, rax");
                        self.ligne("    call rt_concat_ss");
                        return Ok(());
                    }
                }
                let tg = self.env.inferer_type(gauche);
                let td = self.env.inferer_type(droite);
                let double_ = tg == "double" || td == "double";
                self.evaluer(gauche)?;
                if double_ && tg != "double" {
                    self.ligne("    cvtsi2sd xmm0, rax\n    movq rax, xmm0");
                }
                self.push_reg("rax");
                self.evaluer(droite)?;
                if double_ && td != "double" {
                    self.ligne("    cvtsi2sd xmm0, rax\n    movq rax, xmm0");
                }
                self.pop_reg("rcx");
                self.ligne("    xchg rax, rcx");
                if double_ && !matches!(op, OperateurBinaire::Et | OperateurBinaire::Ou) {
                    self.ligne("    movq xmm0, rax");
                    self.ligne("    movq xmm1, rcx");
                    match op {
                        OperateurBinaire::Addition => self.ligne("    addsd xmm0, xmm1"),
                        OperateurBinaire::Soustraction => self.ligne("    subsd xmm0, xmm1"),
                        OperateurBinaire::Multiplication => self.ligne("    mulsd xmm0, xmm1"),
                        OperateurBinaire::Division => self.ligne("    divsd xmm0, xmm1"),
                        OperateurBinaire::Egal => {
                            self.ligne("    comisd xmm0, xmm1\n    sete al\n    setnp dl\n    and al, dl\n    movzx rax, al");
                            return Ok(());
                        }
                        OperateurBinaire::Different => {
                            self.ligne("    comisd xmm0, xmm1\n    setne al\n    setp dl\n    or al, dl\n    movzx rax, al");
                            return Ok(());
                        }
                        OperateurBinaire::PlusPetit => {
                            self.ligne("    comisd xmm0, xmm1\n    setb al\n    movzx rax, al");
                            return Ok(());
                        }
                        OperateurBinaire::PlusGrand => {
                            self.ligne("    comisd xmm0, xmm1\n    seta al\n    movzx rax, al");
                            return Ok(());
                        }
                        OperateurBinaire::PlusPetitEgal => {
                            self.ligne("    comisd xmm0, xmm1\n    setbe al\n    movzx rax, al");
                            return Ok(());
                        }
                        OperateurBinaire::PlusGrandEgal => {
                            self.ligne("    comisd xmm0, xmm1\n    setae al\n    movzx rax, al");
                            return Ok(());
                        }
                        OperateurBinaire::Modulo => {
                            return Err("Modulo sur decimal non supporte".to_string());
                        }
                        OperateurBinaire::Et | OperateurBinaire::Ou => unreachable!(),
                    }
                    self.ligne("    movq rax, xmm0");
                    return Ok(());
                }
                match op {
                    OperateurBinaire::Addition => self.ligne("    add rax, rcx"),
                    OperateurBinaire::Soustraction => self.ligne("    sub rax, rcx"),
                    OperateurBinaire::Multiplication => self.ligne("    imul rax, rcx"),
                    OperateurBinaire::Division | OperateurBinaire::Modulo => {
                        self.ligne("    cqo\n    idiv rcx");
                        if *op == OperateurBinaire::Modulo {
                            self.ligne("    mov rax, rdx");
                        }
                    }
                    OperateurBinaire::Egal => {
                        self.ligne("    cmp rax, rcx\n    sete al\n    movzx rax, al");
                    }
                    OperateurBinaire::Different => {
                        self.ligne("    cmp rax, rcx\n    setne al\n    movzx rax, al");
                    }
                    OperateurBinaire::PlusPetit => {
                        self.ligne("    cmp rax, rcx\n    setl al\n    movzx rax, al");
                    }
                    OperateurBinaire::PlusGrand => {
                        self.ligne("    cmp rax, rcx\n    setg al\n    movzx rax, al");
                    }
                    OperateurBinaire::PlusPetitEgal => {
                        self.ligne("    cmp rax, rcx\n    setle al\n    movzx rax, al");
                    }
                    OperateurBinaire::PlusGrandEgal => {
                        self.ligne("    cmp rax, rcx\n    setge al\n    movzx rax, al");
                    }
                    OperateurBinaire::Et => {
                        self.ligne("    test rax, rax\n    setne al\n    test rcx, rcx\n    setne cl\n    and al, cl\n    movzx rax, al");
                    }
                    OperateurBinaire::Ou => {
                        self.ligne("    test rax, rax\n    setne al\n    test rcx, rcx\n    setne cl\n    or al, cl\n    movzx rax, al");
                    }
                }
            }
            Expression::Unaie { op, operande } => {
                self.evaluer(operande)?;
                match op {
                    OperateurUnaie::Negation => {
                        if self.env.inferer_type(operande) == "double" {
                            self.ligne("    mov rcx, 0x8000000000000000\n    xor rax, rcx");
                        } else {
                            self.ligne("    neg rax");
                        }
                    }
                    OperateurUnaie::Non => {
                        self.ligne("    test rax, rax\n    sete al\n    movzx rax, al");
                    }
                }
            }
            Expression::Appel { .. } => self.evaluer_appel(expr)?,
            Expression::AppelRange(_) => {
                return Err("range() hors d'une boucle pour".to_string());
            }
            Expression::AccesChamp { objet, champ } => {
                let classe = self
                    .env
                    .classe_de_expr(objet, self.classe_courante_ast().as_ref())?;
                let offset = self.offset_champ(&classe, champ)?;
                self.evaluer(objet)?;
                self.ligne(&format!("    mov rax, [rax+{}]", offset));
            }
            Expression::Nouveau { classe, champs } => {
                let taille = self.classes.get(classe).map(|c| c.len()).unwrap_or(0) * 8;
                self.ligne(&format!(
                    "    mov rdi, {}\n    call rt_alloc",
                    taille.max(8)
                ));
                self.push_reg("rax");
                for (nom, valeur) in champs {
                    let offset = self.offset_champ(classe, nom)?;
                    self.evaluer(valeur)?;
                    self.pop_reg("rdi");
                    self.ligne("    mov rsi, rax");
                    self.ligne(&format!("    mov [rdi+{}], rsi", offset));
                    self.push_reg("rdi");
                }
                self.pop_reg("rax");
            }
            Expression::Tableau(elements) => {
                self.ligne(&format!(
                    "    mov rdi, {}\n    call rt_alloc",
                    (elements.len() * 8).max(8)
                ));
                self.push_reg("rax");
                for (i, element) in elements.iter().enumerate() {
                    self.evaluer(element)?;
                    self.pop_reg("rdi");
                    self.ligne("    mov rsi, rax");
                    self.ligne(&format!("    mov [rdi+{}], rsi", i * 8));
                    self.push_reg("rdi");
                }
                self.pop_reg("rax");
            }
            Expression::Liste(elements) => {
                self.ligne("    call rt_liste_creer");
                self.push_reg("rax");
                for element in elements {
                    self.ligne("    mov rax, [r12]");
                    self.push_reg("rax");
                    self.evaluer(element)?;
                    self.pop_reg("rdi");
                    self.ligne("    mov rsi, rax");
                    self.ligne("    call rt_liste_ajoute");
                }
                self.pop_reg("rax");
            }
            Expression::TableauTyped(_) => self.ligne("    xor eax, eax"),
            Expression::AccesTableau { tableau, index } => {
                let liste_type = if let Expression::Ident(nom) = tableau.as_ref() {
                    self.types_listes.get(nom).cloned()
                } else {
                    None
                };
                if let Some(type_elem) = liste_type {
                    self.evaluer(tableau)?;
                    self.push_reg("rax");
                    self.evaluer(index)?;
                    self.pop_reg("rdi");
                    self.ligne("    mov rsi, rax");
                    let getter = match type_elem.as_str() {
                        "int" => "rt_liste_get_i64",
                        "double" => "rt_liste_get_f64",
                        "char*" => "rt_liste_get_str",
                        _ => "rt_liste_get",
                    };
                    self.ligne(&format!("    call {}", getter));
                } else {
                    self.evaluer(tableau)?;
                    self.push_reg("rax");
                    self.evaluer(index)?;
                    self.pop_reg("rcx");
                    self.ligne("    mov rax, [rcx+rax*8]");
                }
            }
            Expression::ListeTaille(expr) => {
                self.evaluer(expr)?;
                self.ligne("    mov rdi, rax\n    call rt_liste_taille");
            }
            Expression::ListeAjoute { liste, valeur } => {
                if let Expression::Ident(nom) = liste.as_ref() {
                    let type_val = self.env.inferer_type(valeur);
                    self.noter_liste(nom, type_val);
                }
                self.evaluer(liste)?;
                self.push_reg("rax");
                self.evaluer(valeur)?;
                self.pop_reg("rdi");
                self.ligne("    mov rsi, rax\n    call rt_liste_ajoute\n    xor eax, eax");
            }
            Expression::ListeSupprime { liste, index } => {
                self.evaluer(liste)?;
                self.push_reg("rax");
                self.evaluer(index)?;
                self.pop_reg("rdi");
                self.ligne("    mov rsi, rax\n    call rt_liste_supprime\n    xor eax, eax");
            }
            Expression::Dictionnaire(paires) => {
                self.ligne("    call rt_dict_creer");
                self.push_reg("rax");
                for (cle, valeur) in paires {
                    self.evaluer(cle)?;
                    self.push_reg("rax");
                    self.evaluer(valeur)?;
                    self.pop_reg("rsi");
                    self.ligne("    mov rdx, rax");
                    self.ligne("    mov rdi, [r12]");
                    self.ligne("    call rt_dict_set");
                }
                self.pop_reg("rax");
            }
        }
        Ok(())
    }

    fn generer_instruction(&mut self, inst: &Instruction) -> Result<(), String> {
        match inst {
            Instruction::Var { nom, type_, valeur } => {
                let offset = self.offset_de(nom)?;
                let est_option = matches!(type_, Some(Type::Option(_) | Type::Resultat(_, _)));
                if let Expression::Dictionnaire(paires) = valeur {
                    let type_val = paires
                        .first()
                        .map(|(_, v)| self.env.inferer_type(v))
                        .unwrap_or_else(|| "int".to_string());
                    self.env.types_dicts.insert(nom.clone(), type_val);
                }
                if matches!(valeur, Expression::Appel { appele, .. } if matches!(appele.as_ref(), Expression::Ident(n) if n == "dictionnaire"))
                {
                    self.env.types_dicts.insert(nom.clone(), "int".to_string());
                }
                if let Expression::Liste(elems) = valeur {
                    let type_elem = elems
                        .first()
                        .map(|e| self.env.inferer_type(e))
                        .unwrap_or_else(|| "void*".to_string());
                    self.types_listes.insert(nom.clone(), type_elem.clone());
                    self.env.types_listes.insert(nom.clone(), type_elem);
                }
                self.evaluer(valeur)?;
                self.ligne(&format!("    mov [rbp-{}], rax", offset));
                if est_option {
                    self.managed_options.push(offset);
                    if !Self::est_constructeur_option(valeur) {
                        self.ligne(&format!(
                            "    mov rdi, [rbp-{}]\n    call rt_option_retenir",
                            offset
                        ));
                    }
                }
                let type_cible = match type_ {
                    Some(t) => analyse_semantique::type_vers_cible(t),
                    None => {
                        if let Expression::Nouveau { classe, .. } = valeur {
                            classe.clone()
                        } else if matches!(valeur, Expression::Dictionnaire(_))
                            || matches!(valeur, Expression::Appel { appele, .. } if matches!(appele.as_ref(), Expression::Ident(n) if n == "dictionnaire"))
                        {
                            "void*".to_string()
                        } else {
                            self.env.inferer_type(valeur)
                        }
                    }
                };
                self.env.types_vars.insert(nom.clone(), type_cible);
            }
            Instruction::Affectation { cible, valeur } => {
                if let Some((nom_dict, cle)) = self.env.dict_cle_appel(cible) {
                    let type_val = self.env.inferer_type(valeur);
                    self.env.types_dicts.insert(nom_dict.clone(), type_val);
                    let offset = self.offset_de(&nom_dict)?;
                    self.ligne(&format!("    mov rax, [rbp-{}]", offset));
                    self.push_reg("rax");
                    self.evaluer(&cle)?;
                    self.push_reg("rax");
                    self.evaluer(valeur)?;
                    self.pop_reg("rsi");
                    self.pop_reg("rdi");
                    self.ligne("    mov rdx, rax");
                    self.ligne("    call rt_dict_set");
                    return Ok(());
                }
                match cible {
                    Expression::Ident(nom) => {
                        let offset = self.offset_de(nom)?;
                        self.evaluer(valeur)?;
                        if self
                            .managed_options
                            .contains(&offset)
                        {
                            self.push_reg("rax");
                            self.ligne(&format!("    mov rdi, [rbp-{}]", offset));
                            self.ligne("    call rt_option_liberer");
                            self.pop_reg("rax");
                            if !Self::est_constructeur_option(valeur) {
                                self.push_reg("rax");
                                self.ligne("    mov rdi, rax");
                                self.ligne("    call rt_option_retenir");
                                self.pop_reg("rax");
                            }
                        }
                        self.ligne(&format!("    mov [rbp-{}], rax", offset));
                    }
                    Expression::Soi => {
                        let offset = self.offset_de("soi")?;
                        self.evaluer(valeur)?;
                        self.ligne(&format!("    mov [rbp-{}], rax", offset));
                    }
                    Expression::AccesChamp { objet, champ } => {
                        let classe = analyse_semantique::inferer_classe_expr(
                            objet,
                            self.classe_courante_ast().as_ref(),
                            &self.env.types_vars,
                        )?;
                        let champ_offset = self.offset_champ(&classe, champ)?;
                        self.evaluer(objet)?;
                        self.push_reg("rax");
                        self.evaluer(valeur)?;
                        self.pop_reg("rdi");
                        self.ligne(&format!("    mov [rdi+{}], rax", champ_offset));
                    }
                    Expression::AccesTableau { tableau, index } => {
                        self.evaluer(tableau)?;
                        self.push_reg("rax");
                        self.evaluer(index)?;
                        self.push_reg("rax");
                        self.evaluer(valeur)?;
                        self.pop_reg("rcx");
                        self.pop_reg("rdi");
                        self.ligne("    mov [rdi+rcx*8], rax");
                    }
                    _ => return Err("Cible d'affectation non supportee".to_string()),
                }
            }
            Instruction::Retour(expr) => {
                self.evaluer(expr)?;
                if let Expression::Ident(nom) = expr {
                    if self
                        .managed_options
                        .contains(self.offsets.get(nom).unwrap_or(&usize::MAX))
                    {
                        self.ligne("    mov rdi, rax\n    call rt_option_retenir");
                    }
                }
                self.ligne(&format!("    jmp {}", self.return_label));
            }
            Instruction::Expression(expr) => {
                if let Expression::Appel { appele, arguments } = expr {
                    if matches!(appele.as_ref(), Expression::Ident(nom) if nom == "propager")
                        && arguments.len() == 1
                    {
                        self.evaluer(&arguments[0])?;
                        self.push_reg("rax");
                        self.ligne("    mov rdi, rax");
                        self.ligne("    call rt_option_est_present");
                        self.pop_reg("rcx");
                        self.ligne("    test eax, eax");
                        let suite = self.label("propager_suite");
                        self.ligne(&format!("    jnz {}", suite));
                        self.ligne("    mov rdi, rcx\n    call rt_option_retenir");
                        self.ligne("    mov rax, rcx");
                        self.ligne(&format!("    jmp {}", self.return_label));
                        self.ligne(&format!("{}:", suite));
                        return Ok(());
                    }
                }
                self.evaluer(expr)?;
            }
            Instruction::Affiche(expr) => {
                self.evaluer(expr)?;
                self.ligne("    mov rdi, rax");
                let type_ = self.env.inferer_type(expr);
                match type_.as_str() {
                    "int" => self.ligne("    call rt_print_i64"),
                    "double" => self.ligne("    call rt_print_f64"),
                    _ => self.ligne("    call rt_print_cstr"),
                }
            }
            Instruction::Saisie {
                nom,
                type_,
                prompt,
                est_nombre,
            } => {
                let offset = self.offset_de(nom)?;
                let label = self.chaine_litterale(&format!("{}: ", prompt));
                self.ligne(&format!("    lea rdi, [rip+{}]", label));
                self.ligne("    call rt_strlen");
                self.ligne("    mov rsi, rax");
                self.ligne(&format!("    lea rdi, [rip+{}]", label));
                self.ligne("    call rt_write");
                if *est_nombre {
                    self.ligne("    lea rdi, [rip+rt_str_nl]");
                    self.ligne("    mov rsi, 1");
                    self.ligne("    call rt_write");
                    self.ligne("    lea rdi, [rip+rt_in_buf]");
                    self.ligne("    mov rsi, 256");
                    self.ligne("    call rt_read_line");
                    let est_entier = matches!(type_, Some(Type::Entier));
                    self.ligne("    lea rdi, [rip+rt_in_buf]");
                    if est_entier {
                        self.ligne("    call rt_parse_i64");
                    } else {
                        self.ligne("    call rt_parse_f64");
                    }
                    self.ligne(&format!("    mov [rbp-{}], rax", offset));
                    let type_c = if est_entier { "int" } else { "double" };
                    self.env.types_vars.insert(nom.clone(), type_c.to_string());
                } else {
                    self.ligne("    call rt_read_line_dyn");
                    self.ligne(&format!("    mov [rbp-{}], rax", offset));
                    self.env.types_vars.insert(nom.clone(), "char*".to_string());
                }
            }
            Instruction::Si {
                condition,
                branche_alors,
                branches_sinon,
                branche_alors_defaut,
            } => {
                let fin = self.label("si_fin");
                let labels_sinon: Vec<String> = (0..branches_sinon.len())
                    .map(|_| self.label("sinon_cond"))
                    .collect();
                let label_defaut = self.label("sinon_defaut");
                let prochain = |i: usize| -> String {
                    if i < labels_sinon.len() {
                        labels_sinon[i].clone()
                    } else if branche_alors_defaut.is_some() {
                        label_defaut.clone()
                    } else {
                        fin.clone()
                    }
                };
                self.evaluer(condition)?;
                self.ligne("    test rax, rax");
                self.ligne(&format!("    jz {}", prochain(0)));
                for inst in branche_alors {
                    self.generer_instruction(inst)?;
                }
                self.ligne(&format!("    jmp {}", fin));
                for (i, (cond, corps)) in branches_sinon.iter().enumerate() {
                    self.ligne(&format!("{}:", labels_sinon[i]));
                    self.evaluer(cond)?;
                    self.ligne("    test rax, rax");
                    self.ligne(&format!("    jz {}", prochain(i + 1)));
                    for inst in corps {
                        self.generer_instruction(inst)?;
                    }
                    self.ligne(&format!("    jmp {}", fin));
                }
                if branche_alors_defaut.is_some() {
                    self.ligne(&format!("{}:", label_defaut));
                    for inst in branche_alors_defaut.as_ref().unwrap() {
                        self.generer_instruction(inst)?;
                    }
                }
                self.ligne(&format!("{}:", fin));
            }
            Instruction::TantQue { condition, corps } => {
                let debut = self.label("while_debut");
                let fin = self.label("while_fin");
                self.ligne(&format!("{}:", debut));
                self.evaluer(condition)?;
                self.ligne("    test rax, rax");
                self.ligne(&format!("    jz {}", fin));
                self.break_labels.push(fin.clone());
                self.continue_labels.push(debut.clone());
                for inst in corps {
                    self.generer_instruction(inst)?;
                }
                self.break_labels.pop();
                self.continue_labels.pop();
                self.ligne(&format!("    jmp {}", debut));
                self.ligne(&format!("{}:", fin));
            }
            Instruction::PourRange {
                var,
                debut,
                fin,
                pas,
                corps,
            } => {
                let offset = self.offset_de(var)?;
                let label_debut = self.label("pour_debut");
                let label_fin = self.label("pour_fin");
                let label_cont = self.label("pour_cont");
                self.evaluer(debut)?;
                self.ligne(&format!("    mov [rbp-{}], rax", offset));
                self.env.types_vars.insert(var.clone(), "int".to_string());
                self.ligne(&format!("{}:", label_debut));
                self.evaluer(fin)?;
                self.ligne("    mov rcx, rax");
                self.ligne(&format!("    mov rax, [rbp-{}]", offset));
                self.ligne("    cmp rax, rcx");
                self.ligne(&format!("    jge {}", label_fin));
                self.break_labels.push(label_fin.clone());
                self.continue_labels.push(label_cont.clone());
                for inst in corps {
                    self.generer_instruction(inst)?;
                }
                self.break_labels.pop();
                self.continue_labels.pop();
                self.ligne(&format!("{}:", label_cont));
                self.evaluer(pas)?;
                self.ligne(&format!("    add [rbp-{}], rax", offset));
                self.ligne(&format!("    jmp {}", label_debut));
                self.ligne(&format!("{}:", label_fin));
            }
            Instruction::PourIn { var, iterable, corps } => {
                let offset = self.offset_de(var)?;
                let idx_offset = self.offsets[&format!("_idx_{}", var)];
                let liste_offset = self.offsets[&format!("_liste_{}", var)];
                let label_debut = self.label("dans_debut");
                let label_fin = self.label("dans_fin");
                let label_cont = self.label("dans_cont");
                self.evaluer(iterable)?;
                self.ligne(&format!("    mov [rbp-{}], rax", liste_offset));
                self.ligne(&format!("    mov qword ptr [rbp-{}], 0", idx_offset));
                let type_elem = self.type_liste(iterable);
                self.env.types_vars.insert(var.clone(), type_elem);
                self.ligne(&format!("{}:", label_debut));
                self.ligne(&format!("    mov rdi, [rbp-{}]", liste_offset));
                self.ligne("    call rt_liste_taille");
                self.ligne("    mov rcx, rax");
                self.ligne(&format!("    mov rax, [rbp-{}]", idx_offset));
                self.ligne("    cmp rax, rcx");
                self.ligne(&format!("    jge {}", label_fin));
                self.ligne(&format!("    mov rdi, [rbp-{}]", liste_offset));
                self.ligne(&format!("    mov rsi, [rbp-{}]", idx_offset));
                self.ligne("    call rt_liste_get");
                self.ligne(&format!("    mov [rbp-{}], rax", offset));
                self.break_labels.push(label_fin.clone());
                self.continue_labels.push(label_cont.clone());
                for inst in corps {
                    self.generer_instruction(inst)?;
                }
                self.break_labels.pop();
                self.continue_labels.pop();
                self.ligne(&format!("{}:", label_cont));
                self.ligne(&format!("    inc qword ptr [rbp-{}]", idx_offset));
                self.ligne(&format!("    jmp {}", label_debut));
                self.ligne(&format!("{}:", label_fin));
            }
            Instruction::Quitter => {
                if let Some(label) = self.break_labels.last() {
                    self.ligne(&format!("    jmp {}", label));
                } else {
                    return Err("Quitter hors d'une boucle".to_string());
                }
            }
        }
        Ok(())
    }
}

impl Generateur for GenerateurAsm {
    fn generer(&mut self, programme: &Programme) -> Result<String, String> {
        self.code.clear();
        self.donnees.clear();
        self.chaines.clear();
        self.env.effacer();
        self.env.construire_env(programme);
        self.types_listes.clear();
        self.compteur = 0;

        for classe in &programme.classes {
            self.classes.insert(classe.nom.clone(), classe.champs.clone());
        }
        for fonction in &programme.fonctions {
            self.signatures.insert(
                fonction.nom.clone(),
                Signature {
                    parametres: fonction.parametres.len(),
                },
            );
        }
        for classe in &programme.classes {
            for methode in &classe.methodes {
                self.signatures.insert(
                    format!("{}_{}", classe.nom, methode.nom),
                    Signature {
                        parametres: methode.parametres.len() + 1,
                    },
                );
            }
        }

        runtime::emettre_runtime(&mut self.code, self.plateforme);
        for classe in &programme.classes {
            for methode in &classe.methodes {
                self.generer_fonction(
                    &format!("{}_{}", classe.nom, methode.nom),
                    &methode.parametres,
                    &methode.corps,
                    Some(classe),
                )?;
            }
        }
        for fonction in &programme.fonctions {
            self.generer_fonction(&fonction.nom, &fonction.parametres, &fonction.corps, None)?;
        }

        self.donnees.push_str(self.plateforme.section_const());
        self.donnees.push('\n');
        for (label, valeur) in &self.chaines {
            self.donnees.push_str(&format!("{}:\n    .asciz \"{}\"\n", label, valeur));
        }
        runtime::emettre_donnees(&mut self.donnees, self.plateforme);
        let assemblage = format!("{}{}", self.code, self.donnees);
        match self.plateforme {
            Plateforme::Macos => Ok(prefixer_symboles_macho(&assemblage)),
            Plateforme::Linux | Plateforme::Windows => Ok(assemblage),
        }
    }
}

/// Sur Mach-O, tous les symboles externes et globaux sont prefixes par `_`.
/// Les etiquettes locales (`.L_*`) et les symboles d'import deja prefixes
/// (`_write`, `__imp_*`) ne sont pas touches ; le contenu des chaines non plus.
fn prefixer_symboles_macho(assemblage: &str) -> String {
    let mut globaux = std::collections::HashSet::new();
    for ligne in assemblage.lines() {
        let Some(nom) = ligne.strip_suffix(':') else {
            continue;
        };
        if !nom.is_empty()
            && nom.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && nom
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            globaux.insert(nom.to_string());
        }
    }

    let mut sortie = String::with_capacity(assemblage.len() + globaux.len() * 2);
    for ligne in assemblage.lines() {
        let ligne_trim = ligne.trim();
        if let Some(nom) = ligne_trim.strip_suffix(':') {
            if globaux.contains(nom) {
                sortie.push_str(&ligne[..ligne.len() - nom.len()]);
                if !nom.starts_with('_') {
                    sortie.push('_');
                }
                sortie.push_str(nom);
                sortie.push(':');
            } else {
                sortie.push_str(ligne);
            }
        } else if let Some(nom) = ligne_trim.strip_prefix(".globl ") {
            sortie.push_str(&ligne[..ligne.len() - nom.len()]);
            if !nom.starts_with('_') {
                sortie.push('_');
            }
            sortie.push_str(nom);
        } else if ligne.contains(".asciz") {
            sortie.push_str(ligne);
        } else {
            let mut resultat = ligne.to_string();
            for nom in &globaux {
                if nom.starts_with('.') || nom.starts_with('_') {
                    continue;
                }
                let prefixe = format!("_{}", nom);
                resultat = resultat.replace(&format!("call {}", nom), &format!("call {}", prefixe));
                resultat = resultat.replace(&format!("jmp {}", nom), &format!("jmp {}", prefixe));
                resultat = resultat.replace(
                    &format!("[rip+{}]", nom),
                    &format!("[rip+{}]", prefixe),
                );
            }
            sortie.push_str(&resultat);
        }
        sortie.push('\n');
    }
    sortie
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
        let mut generateur = GenerateurAsm::avec_plateforme(Plateforme::Linux);
        generateur.generer(&programme).unwrap()
    }

    #[test]
    fn test_generer_programme_simple() {
        let code = compiler_source("fonc principal():\n    affiche(42)\n");
        assert!(code.contains(".intel_syntax noprefix"));
        assert!(code.contains("_start:"));
        assert!(code.contains("principal:"));
        assert!(code.contains("call principal"));
        assert!(code.contains("mov eax, 60"));
        assert!(code.contains("call rt_print_i64"));
    }

    #[test]
    fn test_generer_classe_et_methode() {
        let source = "classe Compteur:\n    valeur: (entier)\n\n    fonc incrementer() -> (entier):\n        soi.valeur = soi.valeur + 1\n        retour soi.valeur\n\nfonc principal():\n    var c = Compteur { valeur: 0 }\n    affiche(c.incrementer())\n";
        let code = compiler_source(source);
        assert!(code.contains("Compteur_incrementer:"));
        assert!(code.contains("call rt_alloc"));
        assert!(code.contains("mov [rdi+0], rax"));
        assert!(code.contains("mov rax, [rax+0]"));
    }

    #[test]
    fn test_generer_liste_dynamique() {
        let source = "fonc principal():\n    var l = liste()\n    ajoute(l, 1)\n    pour x dans l:\n        affiche(x)\n";
        let code = compiler_source(source);
        assert!(code.contains("call rt_liste_creer"));
        assert!(code.contains("call rt_liste_ajoute"));
        assert!(code.contains("call rt_liste_taille"));
        assert!(code.contains("call rt_liste_get"));
    }

    #[test]
    fn test_generer_dictionnaire() {
        let source = "fonc principal():\n    var d = {\"un\": 1}\n    affiche(d.cle(\"un\"))\n    affiche(d.valeur())\n";
        let code = compiler_source(source);
        assert!(code.contains("call rt_dict_creer"));
        assert!(code.contains("call rt_dict_set"));
        assert!(code.contains("call rt_dict_get"));
        assert!(code.contains("call rt_dict_valeurs"));
    }

    #[test]
    fn test_generer_controles() {
        let source = "fonc principal():\n    var i = 0\n    tantque (i < 10):\n        i += 1\n        si (i == 5):\n            quitter\n    affiche(i)\n";
        let code = compiler_source(source);
        assert!(code.contains(".L_while_debut_"));
        assert!(code.contains(".L_si_fin_"));
        assert!(code.contains("jmp .L_while_fin_"));
    }

    #[test]
    fn test_parametres_supplementaires_sur_la_pile() {
        let source = "fonc f(a: (entier), b: (entier), c: (entier), d: (entier), e: (entier), f: (entier), g: (entier)):\n    affiche(a)\n";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();
        let mut parser = AnalyseurSyntaxique::nouveau(jetons);
        let programme = parser.analyser().unwrap();
        let mut generateur = GenerateurAsm::nouveau();
        let code = generateur.generer(&programme).unwrap();
        assert!(code.contains("mov rax, [rbp+16]"));
    }
}
