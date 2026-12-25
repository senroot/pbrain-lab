//! Tâche 6 — scan secrets minimal (§6.2, D23).
//!
//! Détecte des motifs de secrets courants et renvoie **uniquement** le nom du
//! motif et sa plage dans le texte — jamais la valeur du secret (qui n'est
//! jamais persistée). Pas de `secrecy` : aucune valeur n'est stockée, donc
//! aucun stockage temporaire n'est inévitable (le plan ne l'exige que dans ce
//! cas — voir Ruling W).

use std::ops::Range;

use regex::Regex;

/// Détection d'un secret : nom du motif + plage dans le texte (jamais la valeur).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretFinding {
    pub pattern: &'static str,
    pub span: Range<usize>,
}

/// Motifs de secrets courants (nom, regex). Volontairement minimal en
/// incrément 0 ; la liste s'enrichira en phase 3.
const SECRET_PATTERNS: &[(&str, &str)] = &[
    ("openai_key", r"sk-[A-Za-z0-9]{8,}"),
    ("aws_access_key", r"AKIA[0-9A-Z]{12,}"),
    ("github_token", r"ghp_[A-Za-z0-9]{20,}"),
    ("private_key_block", r"-----BEGIN[A-Z ]*PRIVATE KEY-----"),
    ("jwt", r"eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}"),
];

/// Scanne `text` à la recherche de secrets.
///
/// Renvoie les motifs et plages trouvés. La valeur du secret n'est jamais
/// incluse (ni dans le type de retour, ni stockée) — §6.2.
pub fn scan_secrets(text: &str) -> Vec<SecretFinding> {
    let mut findings = Vec::new();
    for (name, pat) in SECRET_PATTERNS {
        // Les motifs sont statiques ; un échec de compilation serait un bug de
        // ce module, pas une donnée fournie par l'appelant.
        let re = match Regex::new(pat) {
            Ok(re) => re,
            Err(_) => continue,
        };
        for m in re.find_iter(text) {
            findings.push(SecretFinding {
                pattern: name,
                span: m.range(),
            });
        }
    }
    findings
}
