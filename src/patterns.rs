use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    pub static ref SENSITIVE_PATTERNS: Vec<(&'static str, Regex)> = vec![
        (
            "RSA/SSH Private Key",
            // Removed the \1 backreference and duplicated the matching group
            Regex::new(r"-----BEGIN (RSA|OPENSSH|DSA|EC|PGP) PRIVATE KEY-----\n[a-zA-Z0-9+/=\n]+\n-----END (RSA|OPENSSH|DSA|EC|PGP) PRIVATE KEY-----").unwrap()
        ),
        (
            "AWS Access Key ID",
            Regex::new(r"(?i)(A3T[A-Z0-9]|AKIA|AGPA|AIDA|AROA|AIPA|ANPA|ANVA|ASIA)[A-Z0-9]{16}").unwrap()
        ),
        (
            "Generic Bearer/API Token",
            // We combined the two strings into one clean raw string literal:
            Regex::new(r#"(?i)(bearer|api[_-]?key|secret|token)[\s:=]+['"]?([a-zA-Z0-9\-_]{20,})['"]?"#).unwrap()
        ),
        (
            "GitHub Personal Access Token",
            Regex::new(r"gh[pousr]_[a-zA-Z0-9]{36}").unwrap()
        )
    ];
}