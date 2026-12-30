/// Plateforme cible pour le backend ASM x86-64.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plateforme {
    Linux,
    Macos,
    Windows,
}

impl Plateforme {
    pub fn depuis_nom(nom: &str) -> Result<Self, String> {
        match nom.to_ascii_lowercase().as_str() {
            "linux" => Ok(Plateforme::Linux),
            "macos" | "mac" | "osx" | "darwin" => Ok(Plateforme::Macos),
            "windows" | "win" | "win64" => Ok(Plateforme::Windows),
            _ => Err(format!(
                "Erreur : cible ASM inconnue '{}' (attendu : linux, macos, windows)",
                nom
            )),
        }
    }

    /// Plateforme de la machine qui execute le compilateur.
    pub fn hote() -> Self {
        match std::env::consts::OS {
            "macos" => Plateforme::Macos,
            "windows" => Plateforme::Windows,
            _ => Plateforme::Linux,
        }
    }

    pub fn nom(&self) -> &'static str {
        match self {
            Plateforme::Linux => "linux",
            Plateforme::Macos => "macos",
            Plateforme::Windows => "windows",
        }
    }

    /// Etiquette du point d'entree dans le source assemble (le prefixe Mach-O
    /// est ajoute ensuite par la passe de symboles globaux).
    pub fn entree(&self) -> &'static str {
        match self {
            Plateforme::Linux => "_start",
            Plateforme::Macos | Plateforme::Windows => "main",
        }
    }

    pub fn section_const(&self) -> &'static str {
        match self {
            Plateforme::Linux => ".section .rodata",
            Plateforme::Macos => ".section __TEXT,__const",
            Plateforme::Windows => ".section .rdata",
        }
    }

    pub fn section_bss(&self) -> &'static str {
        match self {
            Plateforme::Linux => ".section .bss",
            Plateforme::Macos => ".section __DATA,__bss",
            Plateforme::Windows => ".section .bss",
        }
    }

    /// Directif de pile non executable (specifique a ELF).
    pub fn note_stack(&self) -> Option<&'static str> {
        match self {
            Plateforme::Linux => Some(".section .note.GNU-stack,\"\",@progbits"),
            Plateforme::Macos | Plateforme::Windows => None,
        }
    }

    /// Extension de l'executable genere.
    pub fn extension_executable(&self) -> &'static str {
        match self {
            Plateforme::Windows => ".exe",
            Plateforme::Linux | Plateforme::Macos => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_depuis_nom() {
        assert_eq!(Plateforme::depuis_nom("linux").unwrap(), Plateforme::Linux);
        assert_eq!(Plateforme::depuis_nom("macOS").unwrap(), Plateforme::Macos);
        assert_eq!(Plateforme::depuis_nom("win64").unwrap(), Plateforme::Windows);
        assert!(Plateforme::depuis_nom("plan9").is_err());
    }

    #[test]
    fn test_entree_et_sections() {
        assert_eq!(Plateforme::Linux.entree(), "_start");
        assert_eq!(Plateforme::Macos.entree(), "main");
        assert_eq!(Plateforme::Windows.entree(), "main");
        assert_eq!(Plateforme::Macos.section_const(), ".section __TEXT,__const");
        assert_eq!(Plateforme::Windows.section_const(), ".section .rdata");
        assert!(Plateforme::Linux.note_stack().is_some());
        assert!(Plateforme::Macos.note_stack().is_none());
    }
}
