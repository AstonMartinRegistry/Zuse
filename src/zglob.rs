//! Match existing UTF-8 paths with the default glob 0.3.4 options.
pub use glob::PatternError;

enum Mode {
    Exact(String),
    Prefix(String),
    Suffix(String),
    Contains(crate::find::Finder),
    General(glob::Pattern),
}

/// Compile once and reuse across paths. Only fixed, case-sensitive patterns
/// with unrestricted outer stars are specialized. No directory traversal.
pub struct Pattern(Mode);
impl Pattern {
    pub fn new(pattern: &str) -> Result<Self, PatternError> {
        // Validate before specializing so invalid '**' placements remain errors.
        let fallback = glob::Pattern::new(pattern)?;
        let literal = pattern.strip_prefix('*').unwrap_or(pattern);
        let literal = literal.strip_suffix('*').unwrap_or(literal);
        let mode =
            if cfg!(windows) || pattern.contains("**") || literal.contains(['*', '?', '[', ']']) {
                Mode::General(fallback)
            } else {
                match (pattern.starts_with('*'), pattern.ends_with('*')) {
                    (true, true) => Mode::Contains(crate::find::Finder::new(literal)),
                    (true, false) => Mode::Suffix(literal.into()),
                    (false, true) => Mode::Prefix(literal.into()),
                    _ => Mode::Exact(literal.into()),
                }
            };
        Ok(Self(mode))
    }

    /// Equivalent to glob::Pattern::matches on the supplied string.
    pub fn matches(&self, path: &str) -> bool {
        match &self.0 {
            Mode::Exact(s) => path == s,
            Mode::Prefix(s) => path.starts_with(s),
            Mode::Suffix(s) => path.ends_with(s),
            Mode::Contains(f) => f.contains(path),
            Mode::General(p) => p.matches(path),
        }
    }
}

/// Explicit multi-rule engine. Its byte-oriented wildcards and brace
/// alternation differ from Pattern, so never silently convert between them.
#[cfg(feature = "zglob-set")]
pub use globset::{Glob, GlobSet, GlobSetBuilder};
