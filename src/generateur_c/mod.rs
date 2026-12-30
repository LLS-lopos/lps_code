use crate::analyse_semantique::{self, EnvironnementTypes};
use crate::generateur::Generateur;
use crate::arbre_syntaxique::{Type, *};
use std::fmt::Write;

pub struct GenerateurC {
    sortie: String,
    indent: usize,
    env: EnvironnementTypes,
    temp_count: usize,
    concat_instructions: Vec<String>,
    managed_options: Vec<String>,
}

impl GenerateurC {
    pub fn nouveau() -> Self {
        Self {
            sortie: String::new(),
            indent: 0,
            env: EnvironnementTypes::nouveau(),
            temp_count: 0,
            concat_instructions: Vec::new(),
            managed_options: Vec::new(),
        }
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

    fn liberer_options_locales(&mut self) {
        let managed_options = self.managed_options.clone();
        for nom in managed_options {
            self.ligne(&format!("lps_option_liberer({});", nom));
        }
    }

    pub fn generer(&mut self, programme: &Programme) -> Result<String, String> {
        self.sortie.clear();
        self.indent = 0;
        self.env.effacer();
        self.temp_count = 0;
        self.concat_instructions.clear();

        self.env.construire_env(programme);

        self.ligne("#include <stdio.h>");
        self.ligne("#include <stdlib.h>");
        self.ligne("#include <string.h>");
        self.ligne("#include <stdint.h>");
        self.ligne("");
        self.ligne("typedef struct { size_t references; int present; intptr_t valeur; } LpsOption;");
        self.ligne("static void* lps_option_vide(void) {");
        self.ligne("    LpsOption* o = (LpsOption*)calloc(1, sizeof(LpsOption));");
        self.ligne("    if (o) o->references = 1;");
        self.ligne("    return o;");
        self.ligne("}");
        self.ligne("static void* lps_option_valeur(intptr_t valeur) {");
        self.ligne("    LpsOption* o = (LpsOption*)malloc(sizeof(LpsOption));");
        self.ligne("    if (!o) return NULL;");
        self.ligne("    o->references = 1;");
        self.ligne("    o->present = 1; o->valeur = valeur;");
        self.ligne("    return o;");
        self.ligne("}");
        self.ligne("static void* lps_resultat_echec(intptr_t valeur) {");
        self.ligne("    LpsOption* o = (LpsOption*)malloc(sizeof(LpsOption));");
        self.ligne("    if (!o) return NULL;");
        self.ligne("    o->references = 1; o->present = 0; o->valeur = valeur;");
        self.ligne("    return o;");
        self.ligne("}");
        self.ligne("static void* lps_option_retenir(void* ptr) {");
        self.ligne("    if (ptr) ((LpsOption*)ptr)->references += 1;");
        self.ligne("    return ptr;");
        self.ligne("}");
        self.ligne("static void lps_option_liberer(void* ptr) {");
        self.ligne("    if (ptr && --((LpsOption*)ptr)->references == 0) free(ptr);");
        self.ligne("}");
        self.ligne("static int lps_option_est_present(void* ptr) {");
        self.ligne("    return ptr != NULL && ((LpsOption*)ptr)->present;");
        self.ligne("}");
        self.ligne("static int lps_option_lire_entier(void* ptr) {");
        self.ligne("    return ptr ? (int)((LpsOption*)ptr)->valeur : 0;");
        self.ligne("}");
        self.ligne("static double lps_option_lire_decimal(void* ptr) {");
        self.ligne("    union { intptr_t bits; double valeur; } u = {0};");
        self.ligne("    if (ptr) u.bits = ((LpsOption*)ptr)->valeur;");
        self.ligne("    return u.valeur;");
        self.ligne("}");
        self.ligne("static char* lps_option_lire_texte(void* ptr) {");
        self.ligne("    return ptr ? (char*)((LpsOption*)ptr)->valeur : (char*)\"\";");
        self.ligne("}");
        self.ligne("");
        self.ligne("static char* lps_concat3(const char* a, const char* sep, const char* b) {");
        self.ligne("    size_t la = a ? strlen(a) : 0;");
        self.ligne("    size_t ls = sep ? strlen(sep) : 0;");
        self.ligne("    size_t lb = b ? strlen(b) : 0;");
        self.ligne("    char* r = (char*)malloc(la + ls + lb + 1);");
        self.ligne("    if (!r) return (char*)\"\";");
        self.ligne("    if (la) memcpy(r, a, la);");
        self.ligne("    if (ls) memcpy(r + la, sep, ls);");
        self.ligne("    memcpy(r + la + ls, b, lb + 1);");
        self.ligne("    return r;");
        self.ligne("}");
        self.ligne("");
        self.ligne("static char* lps_lire_ligne(const char* prompt) {");
        self.ligne("    if (prompt) { printf(\"%s\", prompt); fflush(stdout); }");
        self.ligne("    size_t cap = 64, len = 0;");
        self.ligne("    char* buf = (char*)malloc(cap);");
        self.ligne("    if (!buf) return (char*)\"\";");
        self.ligne("    int c;");
        self.ligne("    while ((c = getchar()) != EOF && c != '\\n') {");
        self.ligne("        if (len + 1 >= cap) {");
        self.ligne("            cap *= 2;");
        self.ligne("            char* tmp = (char*)realloc(buf, cap);");
        self.ligne("            if (!tmp) break;");
        self.ligne("            buf = tmp;");
        self.ligne("        }");
        self.ligne("        buf[len++] = (char)c;");
        self.ligne("    }");
        self.ligne("    buf[len] = '\\0';");
        self.ligne("    return buf;");
        self.ligne("}");
        self.ligne("");
        self.ligne("int liste_taille(void* ptr) {");
        self.ligne("    if (!ptr) return 0;");
        self.ligne("    int* meta = (int*)((char*)ptr - sizeof(int));");
        self.ligne("    return meta[0];");
        self.ligne("}");
        self.ligne("");
        self.ligne("void liste_ajoute(void** ptr, void* val) {");
        self.ligne("    if (!ptr || !val) return;");
        self.ligne("    int taille = liste_taille(*ptr);");
        self.ligne("    int capa = taille > 0 ? *(int*)((char*)(*ptr) - sizeof(int)) : 0;");
        self.ligne("    int new_capa = capa == 0 ? 4 : capa * 2;");
        self.ligne("    int* new_meta = (int*)realloc(taille > 0 ? (char*)(*ptr) - sizeof(int) : NULL, sizeof(int) + new_capa * sizeof(void*));");
        self.ligne("    if (!new_meta) return;");
        self.ligne("    new_meta[0] = taille + 1;");
        self.ligne("    new_meta[taille + 1] = (int)(size_t)val;");
        self.ligne("    *ptr = (char*)new_meta + sizeof(int);");
        self.ligne("}");
        self.ligne("");
        self.ligne("void liste_supprime_taille(void* ptr, int idx, size_t taille_elem) {");
        self.ligne("    if (!ptr) return;");
        self.ligne("    int taille = liste_taille(ptr);");
        self.ligne("    if (idx < 0 || idx >= taille) return;");
        self.ligne("    int* meta = (int*)((char*)ptr - sizeof(int));");
        self.ligne("    memmove((char*)ptr + (size_t)idx * taille_elem,");
        self.ligne("            (char*)ptr + (size_t)(idx + 1) * taille_elem,");
        self.ligne("            (size_t)(taille - idx - 1) * taille_elem);");
        self.ligne("    meta[0]--;");
        self.ligne("}");
        self.ligne("");
        self.ligne("void liste_supprime(void* ptr, int idx) {");
        self.ligne("    liste_supprime_taille(ptr, idx, sizeof(void*));");
        self.ligne("}");
        self.ligne("void liste_supprime_int(void* ptr, int idx) {");
        self.ligne("    liste_supprime_taille(ptr, idx, sizeof(int));");
        self.ligne("}");
        self.ligne("void liste_supprime_double(void* ptr, int idx) {");
        self.ligne("    liste_supprime_taille(ptr, idx, sizeof(double));");
        self.ligne("}");
        self.ligne("void liste_supprime_char_ptr(void* ptr, int idx) {");
        self.ligne("    liste_supprime_taille(ptr, idx, sizeof(char*));");
        self.ligne("}");
        self.ligne("");

        self.ligne("void* liste_get(void* ptr, int idx) {");
        self.ligne("    if (!ptr) return NULL;");
        self.ligne("    int taille = liste_taille(ptr);");
        self.ligne("    if (idx < 0 || idx >= taille) return NULL;");
        self.ligne("    return ((void**)ptr)[idx];");
        self.ligne("}");
        self.ligne("");

        self.ligne("void liste_ajoute_int(void** ptr, int val) {");
        self.ligne("    if (!ptr) return;");
        self.ligne("    int taille = liste_taille(*ptr);");
        self.ligne("    int capa = taille > 0 ? *(int*)((char*)(*ptr) - sizeof(int)) : 0;");
        self.ligne("    int new_capa = capa == 0 ? 4 : capa * 2;");
        self.ligne("    int* new_meta = (int*)realloc(taille > 0 ? (char*)(*ptr) - sizeof(int) : NULL, sizeof(int) + new_capa * sizeof(int));");
        self.ligne("    if (!new_meta) return;");
        self.ligne("    new_meta[0] = taille + 1;");
        self.ligne("    ((int*)((char*)new_meta + sizeof(int)))[taille] = val;");
        self.ligne("    *ptr = (char*)new_meta + sizeof(int);");
        self.ligne("}");
        self.ligne("");

        self.ligne("int liste_get_int(void* ptr, int idx) {");
        self.ligne("    if (!ptr) return 0;");
        self.ligne("    int taille = liste_taille(ptr);");
        self.ligne("    if (idx < 0 || idx >= taille) return 0;");
        self.ligne("    return ((int*)ptr)[idx];");
        self.ligne("}");
        self.ligne("");

        self.ligne("void liste_ajoute_double(void** ptr, double val) {");
        self.ligne("    if (!ptr) return;");
        self.ligne("    int taille = liste_taille(*ptr);");
        self.ligne("    int capa = taille > 0 ? *(int*)((char*)(*ptr) - sizeof(int)) : 0;");
        self.ligne("    int new_capa = capa == 0 ? 4 : capa * 2;");
        self.ligne("    int* new_meta = (int*)realloc(taille > 0 ? (char*)(*ptr) - sizeof(int) : NULL, sizeof(int) + new_capa * sizeof(double));");
        self.ligne("    if (!new_meta) return;");
        self.ligne("    new_meta[0] = taille + 1;");
        self.ligne("    ((double*)((char*)new_meta + sizeof(int)))[taille] = val;");
        self.ligne("    *ptr = (char*)new_meta + sizeof(int);");
        self.ligne("}");
        self.ligne("");

        self.ligne("double liste_get_double(void* ptr, int idx) {");
        self.ligne("    if (!ptr) return 0;");
        self.ligne("    int taille = liste_taille(ptr);");
        self.ligne("    if (idx < 0 || idx >= taille) return 0;");
        self.ligne("    return ((double*)ptr)[idx];");
        self.ligne("}");
        self.ligne("");

        self.ligne("void liste_ajoute_char_ptr(void** ptr, char* val) {");
        self.ligne("    if (!ptr) return;");
        self.ligne("    int taille = liste_taille(*ptr);");
        self.ligne("    int capa = taille > 0 ? *(int*)((char*)(*ptr) - sizeof(int)) : 0;");
        self.ligne("    int new_capa = capa == 0 ? 4 : capa * 2;");
        self.ligne("    int* new_meta = (int*)realloc(taille > 0 ? (char*)(*ptr) - sizeof(int) : NULL, sizeof(int) + new_capa * sizeof(char*));");
        self.ligne("    if (!new_meta) return;");
        self.ligne("    new_meta[0] = taille + 1;");
        self.ligne("    ((char**)((char*)new_meta + sizeof(int)))[taille] = val;");
        self.ligne("    *ptr = (char*)new_meta + sizeof(int);");
        self.ligne("}");
        self.ligne("");

        self.ligne("char* liste_get_char_ptr(void* ptr, int idx) {");
        self.ligne("    if (!ptr) return NULL;");
        self.ligne("    int taille = liste_taille(ptr);");
        self.ligne("    if (idx < 0 || idx >= taille) return NULL;");
        self.ligne("    return ((char**)ptr)[idx];");
        self.ligne("}");
        self.ligne("");

        self.ligne("typedef struct {");
        self.ligne("    char** cles;");
        self.ligne("    void** valeurs;");
        self.ligne("    int taille;");
        self.ligne("    int capacite;");
        self.ligne("} DictInterne;");
        self.ligne("");
        self.ligne("void* dict_creer() {");
        self.ligne("    DictInterne* d = (DictInterne*)malloc(sizeof(DictInterne));");
        self.ligne("    d->cles = (char**)malloc(4 * sizeof(char*));");
        self.ligne("    d->valeurs = (void**)malloc(4 * sizeof(void*));");
        self.ligne("    d->taille = 0;");
        self.ligne("    d->capacite = 4;");
        self.ligne("    return (void*)d;");
        self.ligne("}");
        self.ligne("");
        self.ligne("void dict_set_str(void* d, char* cle, void* val) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        if (strcmp(dict->cles[i], cle) == 0) {");
        self.ligne("            dict->valeurs[i] = val;");
        self.ligne("            return;");
        self.ligne("        }");
        self.ligne("    }");
        self.ligne("    if (dict->taille >= dict->capacite) {");
        self.ligne("        dict->capacite *= 2;");
        self.ligne("        dict->cles = (char**)realloc(dict->cles, dict->capacite * sizeof(char*));");
        self.ligne("        dict->valeurs = (void**)realloc(dict->valeurs, dict->capacite * sizeof(void*));");
        self.ligne("    }");
        self.ligne("    dict->cles[dict->taille] = cle;");
        self.ligne("    dict->valeurs[dict->taille] = val;");
        self.ligne("    dict->taille++;");
        self.ligne("}");
        self.ligne("");
        self.ligne("void* dict_get_str(void* d, char* cle) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return NULL;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        if (strcmp(dict->cles[i], cle) == 0) {");
        self.ligne("            return dict->valeurs[i];");
        self.ligne("        }");
        self.ligne("    }");
        self.ligne("    return NULL;");
        self.ligne("}");
        self.ligne("");
        self.ligne("void dict_set_int(void* d, char* cle, int val) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        if (strcmp(dict->cles[i], cle) == 0) {");
        self.ligne("            dict->valeurs[i] = (void*)(size_t)val;");
        self.ligne("            return;");
        self.ligne("        }");
        self.ligne("    }");
        self.ligne("    if (dict->taille >= dict->capacite) {");
        self.ligne("        dict->capacite *= 2;");
        self.ligne("        dict->cles = (char**)realloc(dict->cles, dict->capacite * sizeof(char*));");
        self.ligne("        dict->valeurs = (void**)realloc(dict->valeurs, dict->capacite * sizeof(void*));");
        self.ligne("    }");
        self.ligne("    dict->cles[dict->taille] = cle;");
        self.ligne("    dict->valeurs[dict->taille] = (void*)(size_t)val;");
        self.ligne("    dict->taille++;");
        self.ligne("}");
        self.ligne("");
        self.ligne("int dict_get_int(void* d, char* cle) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return 0;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        if (strcmp(dict->cles[i], cle) == 0) {");
        self.ligne("            return (int)(size_t)dict->valeurs[i];");
        self.ligne("        }");
        self.ligne("    }");
        self.ligne("    return 0;");
        self.ligne("}");
        self.ligne("");
        self.ligne("void dict_set_double(void* d, char* cle, double val) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return;");
        self.ligne("    double* p = (double*)malloc(sizeof(double));");
        self.ligne("    *p = val;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        if (strcmp(dict->cles[i], cle) == 0) {");
        self.ligne("            free(dict->valeurs[i]);");
        self.ligne("            dict->valeurs[i] = (void*)p;");
        self.ligne("            return;");
        self.ligne("        }");
        self.ligne("    }");
        self.ligne("    if (dict->taille >= dict->capacite) {");
        self.ligne("        dict->capacite *= 2;");
        self.ligne("        dict->cles = (char**)realloc(dict->cles, dict->capacite * sizeof(char*));");
        self.ligne("        dict->valeurs = (void**)realloc(dict->valeurs, dict->capacite * sizeof(void*));");
        self.ligne("    }");
        self.ligne("    dict->cles[dict->taille] = cle;");
        self.ligne("    dict->valeurs[dict->taille] = (void*)p;");
        self.ligne("    dict->taille++;");
        self.ligne("}");
        self.ligne("");
        self.ligne("double dict_get_double(void* d, char* cle) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return 0.0;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        if (strcmp(dict->cles[i], cle) == 0) {");
        self.ligne("            return *(double*)dict->valeurs[i];");
        self.ligne("        }");
        self.ligne("    }");
        self.ligne("    return 0.0;");
        self.ligne("}");
        self.ligne("");
        self.ligne("void dict_set_char_ptr(void* d, char* cle, char* val) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        if (strcmp(dict->cles[i], cle) == 0) {");
        self.ligne("            dict->valeurs[i] = (void*)val;");
        self.ligne("            return;");
        self.ligne("        }");
        self.ligne("    }");
        self.ligne("    if (dict->taille >= dict->capacite) {");
        self.ligne("        dict->capacite *= 2;");
        self.ligne("        dict->cles = (char**)realloc(dict->cles, dict->capacite * sizeof(char*));");
        self.ligne("        dict->valeurs = (void**)realloc(dict->valeurs, dict->capacite * sizeof(void*));");
        self.ligne("    }");
        self.ligne("    dict->cles[dict->taille] = cle;");
        self.ligne("    dict->valeurs[dict->taille] = (void*)val;");
        self.ligne("    dict->taille++;");
        self.ligne("}");
        self.ligne("");
        self.ligne("char* dict_get_char_ptr(void* d, char* cle) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return NULL;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        if (strcmp(dict->cles[i], cle) == 0) {");
        self.ligne("            return (char*)dict->valeurs[i];");
        self.ligne("        }");
        self.ligne("    }");
        self.ligne("    return NULL;");
        self.ligne("}");
        self.ligne("");
        self.ligne("void* dict_valeurs_int(void* d) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return NULL;");
        self.ligne("    void* result = NULL;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        liste_ajoute_int(&result, (int)(size_t)dict->valeurs[i]);");
        self.ligne("    }");
        self.ligne("    return result;");
        self.ligne("}");
        self.ligne("");
        self.ligne("void* dict_valeurs_double(void* d) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return NULL;");
        self.ligne("    void* result = NULL;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        liste_ajoute_double(&result, *(double*)dict->valeurs[i]);");
        self.ligne("    }");
        self.ligne("    return result;");
        self.ligne("}");
        self.ligne("");
        self.ligne("void* dict_valeurs_char_ptr(void* d) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return NULL;");
        self.ligne("    void* result = NULL;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        liste_ajoute_char_ptr(&result, (char*)dict->valeurs[i]);");
        self.ligne("    }");
        self.ligne("    return result;");
        self.ligne("}");
        self.ligne("");
        self.ligne("void* dict_valeurs_str(void* d) {");
        self.ligne("    DictInterne* dict = (DictInterne*)d;");
        self.ligne("    if (!dict) return NULL;");
        self.ligne("    void* result = NULL;");
        self.ligne("    for (int i = 0; i < dict->taille; i++) {");
        self.ligne("        liste_ajoute(&result, dict->valeurs[i]);");
        self.ligne("    }");
        self.ligne("    return result;");
        self.ligne("}");
        self.ligne("");

        let classes_ordonnees = self.trier_classes_par_composition(&programme.classes)?;
        for classe in classes_ordonnees {
            self.generer_struct_classe(classe)?;
        }

        for classe in &programme.classes {
            self.generer_signatures_methodes(classe)?;
        }

        for fonction in &programme.fonctions {
            let type_retour_c = analyse_semantique::type_vers_cible(&fonction.type_retour);
            let mut params = String::new();
            if fonction.nom == "principal" && fonction.parametres.len() == 2 {
                params.push_str(&format!(
                    "int {}, char** {}",
                    fonction.parametres[0].0, fonction.parametres[1].0
                ));
            } else {
                for (i, (nom, type_)) in fonction.parametres.iter().enumerate() {
                    if i > 0 {
                        params.push_str(", ");
                    }
                    let type_c = analyse_semantique::type_vers_cible(type_);
                    if type_c == "void" || type_c == "void*" {
                        params.push_str(&format!("void* {}", nom));
                    } else if analyse_semantique::est_type_primitif(&type_c) {
                        params.push_str(&format!("{} {}", type_c, nom));
                    } else {
                        let type_non_pointeur = type_c.trim_end_matches('*');
                        params.push_str(&format!("{}* {}", type_non_pointeur, nom));
                    }
                }
            }
            self.ligne(&format!(
                "{} {}({});",
                if fonction.nom == "principal" {
                    "int"
                } else {
                    &type_retour_c
                },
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

    fn trier_classes_par_composition<'a>(
        &self,
        classes: &'a [Classe],
    ) -> Result<Vec<&'a Classe>, String> {
        let connues: std::collections::HashSet<&str> =
            classes.iter().map(|c| c.nom.as_str()).collect();
        let mut ordre: Vec<&'a Classe> = Vec::new();
        let mut visitees: std::collections::HashSet<&str> = std::collections::HashSet::new();
        let mut pile: Vec<&str> = Vec::new();

        fn visiter<'a>(
            classe: &'a Classe,
            classes: &'a [Classe],
            connues: &std::collections::HashSet<&str>,
            ordre: &mut Vec<&'a Classe>,
            visitees: &mut std::collections::HashSet<&'a str>,
            pile: &mut Vec<&'a str>,
        ) -> Result<(), String> {
            if visitees.contains(classe.nom.as_str()) {
                return Ok(());
            }
            if pile.contains(&classe.nom.as_str()) {
                let debut = pile.iter().position(|n| *n == classe.nom).unwrap_or(0);
                let mut cycle: Vec<&str> = pile[debut..].to_vec();
                cycle.push(classe.nom.as_str());
                return Err(format!(
                    "Erreur : composition cyclique de classes : {}",
                    cycle.join(" -> ")
                ));
            }
            pile.push(classe.nom.as_str());
            for champ in &classe.champs {
                if let Type::Classe(dep) = &champ.type_ {
                    if connues.contains(dep.as_str()) {
                        if let Some(classe_dep) = classes.iter().find(|c| &c.nom == dep) {
                            visiter(
                                classe_dep,
                                classes,
                                connues,
                                ordre,
                                visitees,
                                pile,
                            )?;
                        }
                    }
                }
            }
            pile.pop();
            visitees.insert(classe.nom.as_str());
            ordre.push(classe);
            Ok(())
        }

        for classe in classes {
            visiter(
                classe,
                classes,
                &connues,
                &mut ordre,
                &mut visitees,
                &mut pile,
            )?;
        }
        Ok(ordre)
    }

    fn generer_struct_classe(&mut self, classe: &Classe) -> Result<(), String> {
        self.ligne(&format!("typedef struct {} {{", classe.nom));
        self.indent += 1;
        for champ in &classe.champs {
            let type_c = analyse_semantique::type_vers_cible(&champ.type_);
            self.ligne(&format!("{} {};", type_c, champ.nom));
        }
        self.indent -= 1;
        self.ligne(format!("}} {};", classe.nom));
        self.ligne("");
        Ok(())
    }

    fn generer_signatures_methodes(&mut self, classe: &Classe) -> Result<(), String> {
        for methode in &classe.methodes {
            let type_retour_c = analyse_semantique::type_vers_cible(&methode.type_retour);
            let mut params = format!("{}* soi", classe.nom);
            for (nom, type_) in &methode.parametres {
                let type_c = analyse_semantique::type_vers_cible(type_);
                if type_c == "void" || type_c == "void*" {
                    params.push_str(&format!(", void* {}", nom));
                } else if analyse_semantique::est_type_primitif(&type_c) {
                    params.push_str(&format!(", {} {}", type_c, nom));
                } else {
                    let type_non_pointeur = type_c.trim_end_matches('*');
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
            let type_retour_c = analyse_semantique::type_vers_cible(&methode.type_retour);
            let mut params = format!("{}* soi", classe.nom);
            for (nom, type_) in &methode.parametres {
                let type_c = analyse_semantique::type_vers_cible(type_);
                if type_c == "void" || type_c == "void*" {
                    params.push_str(&format!(", void* {}", nom));
                } else if analyse_semantique::est_type_primitif(&type_c) {
                    params.push_str(&format!(", {} {}", type_c, nom));
                } else {
                    let type_non_pointeur = type_c.trim_end_matches('*');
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
                let type_c = analyse_semantique::type_vers_cible(type_);
                let type_stocke = if type_c == "void" || type_c == "void*" {
                    "void*".to_string()
                } else if analyse_semantique::est_type_primitif(&type_c) {
                    type_c
                } else {
                    type_c.trim_end_matches('*').to_string()
                };
                types_vars_methode.insert(nom.clone(), type_stocke);
                types_params_methode.insert(nom.clone(), type_.clone());
                if matches!(type_, Type::Option(_) | Type::Resultat(_, _)) {
                    self.managed_options.push(nom.clone());
                    self.ligne(&format!("lps_option_retenir({});", nom));
                }
            }

            let old_types_vars = std::mem::replace(&mut self.env.types_vars, types_vars_methode);
            let old_types_params = std::mem::replace(&mut self.env.types_params, types_params_methode);

            for instruction in &methode.corps {
                self.generer_instruction(instruction, Some(classe))?;
            }
            self.liberer_options_locales();
            self.managed_options.clear();

            self.env.types_vars = old_types_vars;
            self.env.types_params = old_types_params;

            self.indent -= 1;
            self.ligne("}");
            self.ligne("");
        }
        Ok(())
    }

    fn generer_fonction(&mut self, fonction: &Fonction, nom_c: &str) -> Result<(), String> {
        let type_retour_c = analyse_semantique::type_vers_cible(&fonction.type_retour);
        let mut params = String::new();
        if nom_c == "main" && fonction.parametres.len() == 2 {
            params.push_str(&format!(
                "int {}, char** {}",
                fonction.parametres[0].0, fonction.parametres[1].0
            ));
        } else {
            for (i, (nom, type_)) in fonction.parametres.iter().enumerate() {
                if i > 0 {
                    params.push_str(", ");
                }
                let type_c = analyse_semantique::type_vers_cible(type_);
                if type_c == "void" || type_c == "void*" {
                    params.push_str(&format!("void* {}", nom));
                } else if analyse_semantique::est_type_primitif(&type_c) {
                    params.push_str(&format!("{} {}", type_c, nom));
                } else {
                    let type_non_pointeur = type_c.trim_end_matches('*');
                    params.push_str(&format!("{}* {}", type_non_pointeur, nom));
                }
            }
        }

        let type_retour_effectif = if nom_c == "main" {
            "int"
        } else {
            &type_retour_c
        };
        self.ligne(&format!("{} {}({}) {{", type_retour_effectif, nom_c, params));
        self.indent += 1;

        let old_types_vars = std::mem::replace(&mut self.env.types_vars, std::collections::HashMap::new());
        let old_types_params = std::mem::replace(&mut self.env.types_params, std::collections::HashMap::new());
        let old_types_listes = std::mem::replace(&mut self.env.types_listes, std::collections::HashMap::new());
        let old_types_dicts = std::mem::replace(&mut self.env.types_dicts, std::collections::HashMap::new());

        for (nom, type_) in &fonction.parametres {
            let type_c = analyse_semantique::type_vers_cible(type_);
            let type_stocke = if type_c == "void" || type_c == "void*" {
                "void*".to_string()
            } else if analyse_semantique::est_type_primitif(&type_c) {
                type_c
            } else {
                type_c.trim_end_matches('*').to_string()
            };
            self.env.types_vars.insert(nom.clone(), type_stocke);
            self.env.types_params.insert(nom.clone(), type_.clone());
            if matches!(type_, Type::Option(_) | Type::Resultat(_, _)) {
                self.managed_options.push(nom.clone());
                self.ligne(&format!("lps_option_retenir({});", nom));
            }
        }

        for instruction in &fonction.corps {
            self.generer_instruction(instruction, None)?;
        }
        self.liberer_options_locales();
        self.managed_options.clear();

        self.env.types_vars = old_types_vars;
        self.env.types_params = old_types_params;
        self.env.types_listes = old_types_listes;
        self.env.types_dicts = old_types_dicts;

        if nom_c == "main" {
            self.ligne("return 0;");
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
            Instruction::Var { nom, type_: _, valeur: Expression::Dictionnaire(paires) } => {
                let val_type = paires.first()
                    .map(|(_, v)| analyse_semantique::inferer_type_cible(v))
                    .unwrap_or_else(|| "int".to_string());
                self.ligne(&format!("void* {} = dict_creer();", nom));
                for (cle_expr, val_expr) in paires {
                    let cle = self.generer_expression(cle_expr, classe_courante)?;
                    let val = self.generer_expression(val_expr, classe_courante)?;
                    let func = match val_type.as_str() {
                        "int" => "dict_set_int",
                        "double" => "dict_set_double",
                        "char*" => "dict_set_char_ptr",
                        _ => "dict_set_str",
                    };
                    self.ligne(&format!("{}({}, {}, {});", func, nom, cle, val));
                }
                self.env.types_vars.insert(nom.clone(), "void*".to_string());
                self.env.types_dicts.insert(nom.clone(), val_type);
            }
            Instruction::Var { nom, type_, valeur } => {
                let est_option = matches!(type_, Some(Type::Option(_) | Type::Resultat(_, _)));
                let est_tableau = matches!(valeur, Expression::Tableau(_));
                let type_c = match type_ {
                    Some(t) => analyse_semantique::type_vers_cible(t),
                    None => self.env.inferer_type(valeur),
                };
                let expr = self.generer_expression(valeur, classe_courante)?;

                let type_nom = if type_c == "char*" || type_c == "void*" {
                    type_c.clone()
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
                if est_option {
                    self.managed_options.push(nom.clone());
                    if !Self::est_constructeur_option(valeur) {
                        self.ligne(&format!("lps_option_retenir({});", nom));
                    }
                }
                let is_dict = matches!(valeur, Expression::Dictionnaire(_))
                    || matches!(valeur, Expression::Appel { appele, .. } if matches!(appele.as_ref(), Expression::Ident(n) if n == "dictionnaire"));
                if is_dict {
                    self.env.types_dicts.insert(nom.clone(), "int".to_string());
                }
                self.env.types_vars.insert(nom.clone(), type_nom);
            }
            Instruction::Affectation { cible, valeur } => {
                let dict_info = self.env.dict_cle_appel(cible)
                    .filter(|(nom, _)| self.env.types_dicts.contains_key(nom))
                    .map(|(nom, cle)| {
                        let val_type = self.env.types_dicts.get(&nom).cloned().unwrap_or_else(|| "int".to_string());
                        (nom, cle.clone(), val_type)
                    });
                if let Some((nom_dict, cle_expr, stored_val_type)) = dict_info {
                    let dict_str = self.generer_expression(&Expression::Ident(nom_dict.clone()), classe_courante)?;
                    let cle_str = self.generer_expression(&cle_expr, classe_courante)?;
                    let val_str = self.generer_expression(valeur, classe_courante)?;
                    let val_type = if stored_val_type == "int" {
                        let inferred = self.env.inferer_type(valeur);
                        if inferred != "int" { inferred } else { stored_val_type.clone() }
                    } else {
                        stored_val_type.clone()
                    };
                    let func = match val_type.as_str() {
                        "int" => "dict_set_int",
                        "double" => "dict_set_double",
                        "char*" => "dict_set_char_ptr",
                        _ => "dict_set_str",
                    };
                    self.env.types_dicts.insert(nom_dict.clone(), val_type);
                    self.ligne(&format!("{}({}, {}, {});", func, dict_str, cle_str, val_str));
                } else {
                    let cible_str = self.generer_expression(cible, classe_courante)?;
                    let valeur_str = self.generer_expression(valeur, classe_courante)?;
                    if let Expression::Ident(nom) = cible {
                        if self.managed_options.contains(nom) {
                            let temporaire = format!("__lps_assign_{}", self.temp_count);
                            self.temp_count += 1;
                            self.ligne(&format!("void* {} = {};", temporaire, valeur_str));
                            if !Self::est_constructeur_option(valeur) {
                                self.ligne(&format!("lps_option_retenir({});", temporaire));
                            }
                            self.ligne(&format!("lps_option_liberer({});", nom));
                            self.ligne(&format!("{} = {};", cible_str, temporaire));
                        } else {
                            self.ligne(&format!("{} = {};", cible_str, valeur_str));
                        }
                    } else {
                        self.ligne(&format!("{} = {};", cible_str, valeur_str));
                    }
                }
            }
            Instruction::Retour(expr) => {
                let expr_str = self.generer_expression(expr, classe_courante)?;
                if let Expression::Ident(nom) = expr {
                    if self.managed_options.contains(nom) {
                        self.ligne(&format!("lps_option_retenir({});", expr_str));
                    }
                }
                self.liberer_options_locales();
                self.ligne(&format!("return {};", expr_str));
            }
            Instruction::Expression(expr) => {
                if let Expression::Appel { appele, arguments } = expr {
                    if matches!(appele.as_ref(), Expression::Ident(nom) if nom == "propager")
                        && arguments.len() == 1
                    {
                        let valeur = self.generer_expression(&arguments[0], classe_courante)?;
                        let temporaire = format!("__lps_propagation_{}", self.temp_count);
                        self.temp_count += 1;
                        self.ligne(&format!("void* {} = {};", temporaire, valeur));
                        self.ligne(&format!(
                            "if (!lps_option_est_present({0})) return {0};",
                            temporaire
                        ));
                        return Ok(());
                    }
                }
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
            Instruction::PourRange {
                var,
                debut,
                fin,
                pas,
                corps,
            } => {
                let debut_str = self.generer_expression(debut, classe_courante)?;
                let fin_str = self.generer_expression(fin, classe_courante)?;
                let pas_str = self.generer_expression(pas, classe_courante)?;
                self.ligne(&format!(
                    "for (int {var} = {debut}; {var} < {fin}; {var} += {pas}) {{",
                    var = var,
                    debut = debut_str,
                    fin = fin_str,
                    pas = pas_str
                ));
                self.indent += 1;
                for inst in corps {
                    self.generer_instruction(inst, classe_courante)?;
                }
                self.indent -= 1;
                self.ligne("}");
            }
            Instruction::PourIn {
                var,
                iterable,
                corps,
            } => {
                let iter_str = self.generer_expression(iterable, classe_courante)?;
                let iter_type = self.env.inferer_type(iterable);

                let mut iter_type_str = iter_type.clone();
                if let Expression::Ident(nom) = iterable.as_ref() {
                    if let Some(list_type) = self.env.types_listes.get(nom) {
                        iter_type_str = format!("{}*", list_type);
                    }
                }

                self.ligne(&format!(
                    "for (int _idx_{var} = 0; _idx_{var} < liste_taille({iter_str}); _idx_{var}++) {{",
                    var = var,
                    iter_str = iter_str
                ));
                self.indent += 1;
                let (c_type, getter) = match iter_type_str.as_str() {
                    "int*" | "int" | "long" => ("int".to_string(), "liste_get_int".to_string()),
                    "double*" | "double" => ("double".to_string(), "liste_get_double".to_string()),
                    "char**" | "char*" => ("char*".to_string(), "liste_get_char_ptr".to_string()),
                    t if t.ends_with('*') => {
                        (t.replace("*", "").to_string(), "liste_get".to_string())
                    }
                    _ => ("void*".to_string(), "liste_get".to_string()),
                };
                self.env.types_vars.insert(var.clone(), c_type.clone());
                self.ligne(&format!(
                    "{c_type} {var} = ({c_type}){getter}({iter_str}, _idx_{var});",
                    var = var,
                    iter_str = iter_str,
                    c_type = c_type,
                    getter = getter
                ));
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
                let type_expr = self.env.inferer_type(expr);
                let format_char = match type_expr.as_str() {
                    "int" => "d",
                    "double" => "lf",
                    _ => "s",
                };
                let final_expr =
                    if format_char == "s" && expr_str.starts_with('"') && expr_str.ends_with('"') {
                        let inner = &expr_str[1..expr_str.len() - 1];
                        let escaped = inner
                            .replace('\n', "\\n")
                            .replace('\\', "\\\\")
                            .replace('"', "\\\"");
                        format!("\"{}\"", escaped)
                    } else {
                        expr_str
                    };
                let c_code = format!("printf(\"%{0}SLN\", {1});", format_char, final_expr)
                    .replace("SLN", "\\n");
                self.ligne(&c_code);
            }
            Instruction::Saisie {
                nom,
                type_,
                prompt,
                est_nombre,
            } => {
                if *est_nombre {
                    let type_c = match type_ {
                        Some(t) => analyse_semantique::type_vers_cible(t),
                        None => "double".to_string(),
                    };
                    let format_spec = match type_ {
                        Some(t) => match t {
                            Type::Entier => "%d",
                            Type::Decimal => "%lf",
                            _ => "%lf",
                        },
                        None => "%lf",
                    };
                    self.ligne(&format!("{} {};", type_c, nom));
                    self.ligne(&format!(r#"printf("%s\n", "{}: ");"#, prompt));
                    self.ligne(&format!("scanf(\"{}\", &{});", format_spec, nom));
                self.env.types_vars.insert(nom.clone(), type_c.clone());
                } else {
                    self.ligne(&format!(
                        "char* {} = lps_lire_ligne(\"{}: \");",
                        nom, prompt
                    ));
                    self.env.types_vars.insert(nom.clone(), "char*".to_string());
                }
            }
        }
        Ok(())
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
                    let type_g = self.env.inferer_type(gauche);
                    let type_d = self.env.inferer_type(droite);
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

                if let Expression::Ident(nom) = appele.as_ref() {
                    match (nom.as_str(), arguments.len()) {
                        ("option_vide", 0) => return Ok("lps_option_vide()".to_string()),
                        ("option_valeur" | "succes", 1) => {
                            return Ok(format!(
                                "lps_option_valeur((intptr_t)({}))",
                                args_str[0]
                            ));
                        }
                        ("echec", 1) => {
                            return Ok(format!(
                                "lps_resultat_echec((intptr_t)({}))",
                                args_str[0]
                            ));
                        }
                        ("option_est_present" | "resultat_est_succes", 1) => {
                            return Ok(format!("lps_option_est_present({})", args_str[0]));
                        }
                        ("faible_ref", 1) => {
                            if let Expression::Ident(nom) = &arguments[0] {
                                return Ok(format!("((void*)&{})", nom));
                            }
                            return Ok(format!("((void*)({}))", args_str[0]));
                        }
                        (nom, 1)
                            if nom == "option_lire_entier"
                                || nom == "resultat_lire_entier" =>
                        {
                            return Ok(format!("lps_option_lire_entier({})", args_str[0]));
                        }
                        (nom, 1)
                            if nom == "option_lire_decimal"
                                || nom == "resultat_lire_decimal" =>
                        {
                            return Ok(format!("lps_option_lire_decimal({})", args_str[0]));
                        }
                        (nom, 1)
                            if nom == "option_lire_texte"
                                || nom == "resultat_lire_texte" =>
                        {
                            return Ok(format!("lps_option_lire_texte({})", args_str[0]));
                        }
                        _ => {}
                    }
                }

                match appele.as_ref() {
                    Expression::AccesChamp { objet, champ } => {
                        if champ == "cle" {
                            if let Expression::Ident(obj_nom) = objet.as_ref() {
                                let val_type = self.env.types_dicts.get(obj_nom).cloned();
                                if let Some(ref val_type) = val_type {
                                    let obj_str = self.generer_expression(objet, classe_courante)?;
                                    let key_str = args_str[0].clone();
                                    let func = match val_type.as_str() {
                                        "int" => "dict_get_int",
                                        "double" => "dict_get_double",
                                        "char*" => "dict_get_char_ptr",
                                        _ => "dict_get_str",
                                    };
                                    return Ok(format!("{}({}, {})", func, obj_str, key_str));
                                }
                            }
                        } else if champ == "valeur" && arguments.is_empty() {
                            if let Expression::Appel { appele: inner_appele, arguments: inner_args } = objet.as_ref() {
                                if let Expression::AccesChamp { objet: inner_objet, champ: inner_champ } = inner_appele.as_ref() {
                                    if inner_champ == "cle" && inner_args.len() == 1 {
                                        if let Expression::Ident(obj_nom) = inner_objet.as_ref() {
                                            if self.env.types_dicts.contains_key(obj_nom) {
                                                let val_type = self.env.types_dicts.get(obj_nom).cloned().unwrap_or_default();
                                                let obj_str = self.generer_expression(inner_objet, classe_courante)?;
                                                let key_str = self.generer_expression(&inner_args[0], classe_courante)?;
                                                let func = match val_type.as_str() {
                                                    "int" => "dict_get_int",
                                                    "double" => "dict_get_double",
                                                    "char*" => "dict_get_char_ptr",
                                                    _ => "dict_get_str",
                                                };
                                                return Ok(format!("{}({}, {})", func, obj_str, key_str));
                                            }
                                        }
                                    }
                                }
                            }
                            if let Expression::Ident(obj_nom) = objet.as_ref() {
                                let val_type = self.env.types_dicts.get(obj_nom).cloned();
                                if let Some(ref val_type) = val_type {
                                    let obj_str = self.generer_expression(objet, classe_courante)?;
                                    let func = match val_type.as_str() {
                                        "int" => "dict_valeurs_int",
                                        "double" => "dict_valeurs_double",
                                        "char*" => "dict_valeurs_char_ptr",
                                        _ => "dict_valeurs_str",
                                    };
                                    return Ok(format!("{}({})", func, obj_str));
                                }
                            }
                        }
                        let obj_str = self.generer_expression(objet, classe_courante)?;
                        let classe_obj =
                            self.env.classe_de_expr(objet, classe_courante)?;
                        let nom_complet = format!("{}_{}", classe_obj, champ);
                        let args = if args_str.is_empty() {
                            format!("&{}", obj_str)
                        } else {
                            let args_ref: Vec<String> = args_str
                                .iter()
                                .map(|a| {
                                    let type_arg =
                                        self.env.types_vars.get(a).cloned().unwrap_or_else(|| {
                                            analyse_semantique::inferer_type_cible(&Expression::Ident(a.clone()))
                                        });
                                    if analyse_semantique::est_type_primitif(&type_arg)
                                        || type_arg == "void*"
                                    {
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
                        if nom == "dictionnaire" {
                            return Ok("dict_creer()".to_string());
                        }
                        let args_ref: Vec<String> = args_str
                            .iter()
                            .map(|a| {
                                let type_arg =
                                    self.env.types_vars.get(a).cloned().unwrap_or_else(|| {
                                        analyse_semantique::inferer_type_cible(&Expression::Ident(a.clone()))
                                    });
                                if analyse_semantique::est_type_primitif(&type_arg)
                                    || type_arg == "void*"
                                {
                                    a.clone()
                                } else {
                                    format!("&{}", a)
                                }
                            })
                            .collect();
                        Ok(format!("{}({})", nom, args_ref.join(", ")))
                    }
                    _ => Err(format!("Erreur : appel non supporte : {:?}", appele)),
                }
            }
            Expression::AppelRange(args) => {
                let args_str: Vec<String> = args
                    .iter()
                    .map(|a| self.generer_expression(a, classe_courante))
                    .collect::<Result<Vec<_>, _>>()?;
                match args.len() {
                    1 => Ok(format!("range({})", args_str[0])),
                    2 => Ok(format!("range({}, {})", args_str[0], args_str[1])),
                    3 => Ok(format!(
                        "range({}, {}, {})",
                        args_str[0], args_str[1], args_str[2]
                    )),
                    _ => Err("range attend 1 à 3 arguments".to_string()),
                }
            }
            Expression::AccesChamp { objet, champ } => {
                let obj_str = self.generer_expression(objet, classe_courante)?;
                let type_obj = self.env.inferer_type_expr(objet);
                if type_obj == "void*" {
                    if let Expression::Ident(nom) = objet.as_ref() {
                        if let Some(type_) = self.env.types_params.get(nom) {
                            if matches!(type_, Type::ClasseGenerique) {
                                if let Some(type_real) = self.env.types_vars.get(nom) {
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
                    if let Some(type_) = self.env.types_params.get(nom) {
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
                let type_c = analyse_semantique::type_vers_cible(type_elem);
                Ok(format!("{}[]", type_c))
            }
            Expression::AccesTableau { tableau, index } => {
                let tab = self.generer_expression(tableau, classe_courante)?;
                let idx = self.generer_expression(index, classe_courante)?;
                if let Expression::Ident(nom) = tableau.as_ref() {
                    if let Some(type_elem) = self.env.types_listes.get(nom) {
                        let getter = match type_elem.as_str() {
                            "int" => "liste_get_int",
                            "double" => "liste_get_double",
                            "char*" => "liste_get_char_ptr",
                            _ => "liste_get",
                        };
                        return Ok(format!("{}({}, {})", getter, tab, idx));
                    }
                }
                Ok(format!("{}[{}]", tab, idx))
            }
            Expression::Liste(elements) => {
                let type_elem = if elements.is_empty() {
                    "int".to_string()
                } else {
                    analyse_semantique::inferer_type_cible(&elements[0])
                };
                if elements.is_empty() {
                    Ok("((void*)malloc(4 * sizeof(void*)))".to_string())
                } else {
                    let mut init = String::new();
                    for (i, elem) in elements.iter().enumerate() {
                        if i > 0 {
                            init.push_str(", ");
                        }
                        let val_str = self.generer_expression(elem, classe_courante)?;
                        init.push_str(&val_str);
                    }
                    Ok(format!("(({}[]){{ {} }})", type_elem, init))
                }
            }
            Expression::ListeTaille(liste) => {
                let list = self.generer_expression(liste, classe_courante)?;
                Ok(format!("liste_taille({})", list))
            }
            Expression::ListeAjoute { liste, valeur } => {
                let list = self.generer_expression(liste, classe_courante)?;
                let val = self.generer_expression(valeur, classe_courante)?;
                let type_val = analyse_semantique::inferer_type_cible(valeur);

                if let Expression::Ident(nom) = liste.as_ref() {
                    self.env.types_listes.insert(nom.clone(), type_val.clone());
                }

                let (func, cast) = match type_val.as_str() {
                    "int" => ("liste_ajoute_int", "int".to_string()),
                    "double" => ("liste_ajoute_double", "double".to_string()),
                    "char*" => ("liste_ajoute_char_ptr", "char*".to_string()),
                    _ => ("liste_ajoute_int", "int".to_string()),
                };
                Ok(format!("{}((void**)&{}, ({})({}))", func, list, cast, val))
            }
            Expression::ListeSupprime { liste, index } => {
                let list = self.generer_expression(liste, classe_courante)?;
                let idx = self.generer_expression(index, classe_courante)?;
                let func = if let Expression::Ident(nom) = liste.as_ref() {
                    match self.env.types_listes.get(nom).map(String::as_str) {
                        Some("int") => "liste_supprime_int",
                        Some("double") => "liste_supprime_double",
                        Some("char*") => "liste_supprime_char_ptr",
                        _ => "liste_supprime",
                    }
                } else {
                    "liste_supprime"
                };
                Ok(format!("{}((void*){}, {})", func, list, idx))
            }
            Expression::Dictionnaire(paires) => {
                if paires.is_empty() {
                    Ok("dict_creer()".to_string())
                } else {
                    self.temp_count += 1;
                    let temp_nom = format!("_dict{}", self.temp_count);
                    self.ligne(&format!("void* {} = dict_creer();", temp_nom));
                    let val_type = analyse_semantique::inferer_type_cible(&paires[0].1);
                    for (cle_expr, val_expr) in paires {
                        let cle = self.generer_expression(cle_expr, classe_courante)?;
                        let val = self.generer_expression(val_expr, classe_courante)?;
                        let func = match val_type.as_str() {
                            "int" => "dict_set_int",
                            "double" => "dict_set_double",
                            "char*" => "dict_set_char_ptr",
                            _ => "dict_set_str",
                        };
                        self.ligne(&format!("{}({}, {}, {});", func, temp_nom, cle, val));
                    }
                    Ok(temp_nom)
                }
            }
            Expression::RetourLigne => Ok("\"\\n\"".to_string()),
            Expression::Tabulation => Ok("\"\\t\"".to_string()),
        }
    }

    fn ligne(&mut self, texte: impl AsRef<str>) {
        let indent_str = "    ".repeat(self.indent);
        writeln!(self.sortie, "{}{}", indent_str, texte.as_ref()).unwrap();
    }

    fn generer_concatenation(
        &mut self,
        gauche: &Expression,
        droite: &Expression,
        classe_courante: Option<&Classe>,
    ) -> Result<String, String> {
        let g = self.generer_expression(gauche, classe_courante)?;
        let d = self.generer_expression(droite, classe_courante)?;

        let type_g = self.env.inferer_type(gauche);
        let type_d = self.env.inferer_type(droite);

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

        self.ligne(&format!("char {}_g[128];", temp_nom));
        self.ligne(&format!(
            "snprintf({}_g, sizeof({}_g), \"{}\", {});",
            temp_nom, temp_nom, fmt_g, g_val
        ));
        self.ligne(&format!("char {}_d[128];", temp_nom));
        self.ligne(&format!(
            "snprintf({}_d, sizeof({}_d), \"{}\", {});",
            temp_nom, temp_nom, fmt_d, d_val
        ));
        self.ligne(&format!(
            "char* {} = lps_concat3({}_g, \" \", {}_d);",
            temp_nom, temp_nom, temp_nom
        ));

        Ok(temp_nom)
    }

}

impl Generateur for GenerateurC {
    fn generer(&mut self, programme: &Programme) -> Result<String, String> {
        GenerateurC::generer(self, programme)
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
        assert!(code_c.contains("int main()"));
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
        let source = "fonc compter():\n    pour i dans range(10):\n        affiche(i)\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("for (int i = 0; i < 10; i += 1)"));
    }

    #[test]
    fn test_parametres_types() {
        let source = "fonc ajouter(a: (entier), b: (entier)) -> (entier):\n    retour a + b\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("int ajouter(int a, int b)"));
    }

    #[test]
    fn test_generer_dictionnaire() {
        let source = "fonc principal():\n    var d = {\"un\": 1, \"deux\": 2}\n    d.cle(\"un\") = 42\n    affiche(d.cle(\"un\"))\n    affiche(d.valeur())\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("dict_creer()"));
        assert!(code_c.contains("dict_set_int(d, \"un\", 1)"));
        assert!(code_c.contains("dict_get_int(d, \"un\")"));
        assert!(code_c.contains("dict_valeurs_int(d)"));
    }

    #[test]
    fn test_generer_liste_typée() {
        let source = "fonc principal():\n    var l = liste()\n    ajoute(l, 1)\n    pour x dans l:\n        affiche(x)\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("liste_ajoute_int"));
        assert!(code_c.contains("liste_get_int"));
    }

    #[test]
    fn test_parametre_texte_pointeur() {
        let source = "fonc dire(nom: (texte)) -> (texte):\n    retour nom\nclasse A:\n    fonc dire(nom: (texte)) -> (texte):\n        retour nom\n";
        let code_c = compiler_source(source);
        assert!(code_c.contains("char* dire(char* nom);"));
        assert!(code_c.contains("char* dire(char* nom) {"));
        assert!(code_c.contains("char* A_dire(A* soi, char* nom);"));
        assert!(code_c.contains("char* A_dire(A* soi, char* nom) {"));
    }

    #[test]
    fn test_appel_non_supporte_message_contextuel() {
        let source = "fonc principal():\n    var x = soi(1)\n";
        let mut lexer = AnalyseurLexical::nouveau(source);
        let jetons = lexer.analyser().unwrap();
        let mut parser = AnalyseurSyntaxique::nouveau(jetons);
        let programme = parser.analyser().unwrap();
        let mut generateur = GenerateurC::nouveau();
        let err = generateur.generer(&programme).unwrap_err();
        assert!(err.contains("appel non supporte"), "message: {}", err);
    }
}
