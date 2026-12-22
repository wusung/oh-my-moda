use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;
use std::io::{self, Write};

fn show(prompt: &str) -> io::Result<()> {
    let mut out = io::stdout();
    write!(out, "{prompt}")?;
    out.flush()
}

/// A helper for fuzzy matching and input.
pub struct Input {
    matcher: SkimMatcherV2,
}

impl Input {
    pub fn new() -> Self {
        Self {
            matcher: SkimMatcherV2::default(),
        }
    }

    /// Given a list of options and a query, return the indices of the best matches.
    pub fn fuzzy_select<'a>(&self, options: &'a [String], query: &str) -> Vec<(usize, i64)> {
        let mut matches: Vec<(usize, i64)> = options
            .iter()
            .enumerate()
            .filter_map(|(i, option)| {
                self.matcher
                    .fuzzy_match(option, query)
                    .map(|score| (i, score))
            })
            .collect();
        // Sort by score descending (higher score is better)
        matches.sort_by(|a, b| b.1.cmp(&a.1));
        matches
    }

    /// Prompt the user for input (placeholder: in a real app we would use crossterm to read input).
    pub fn prompt(&self, prompt: &str) -> io::Result<String> {
        let mut input = String::new();
        crate::stdin_gate::ask_line(|| show(prompt), &mut input)?;
        Ok(input.trim().to_string())
    }
}
