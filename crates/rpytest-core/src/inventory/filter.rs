//! Boolean expressions shared by the CLI cache and the daemon.

use std::iter::Peekable;
use std::str::SplitWhitespace;

/// Parse the two selectors once, then apply both to each candidate test.
#[derive(Debug)]
pub struct TestFilter {
    keyword: Option<Expr>,
    marker: Option<Expr>,
}

impl TestFilter {
    pub fn parse(keyword: Option<&str>, marker: Option<&str>) -> Result<Self, String> {
        Ok(Self {
            keyword: parse("-k", keyword)?,
            marker: parse("-m", marker)?,
        })
    }

    pub fn matches(&self, node_id: &str, keywords: &[String], markers: &[String]) -> bool {
        if let Some(expr) = &self.keyword {
            let id = node_id.to_lowercase();
            if !expr.eval(&|word| {
                id.contains(word)
                    || keywords
                        .iter()
                        .chain(markers)
                        .any(|k| k.to_lowercase().contains(word))
            }) {
                return false;
            }
        }
        self.marker.as_ref().map_or(true, |expr| {
            expr.eval(&|word| markers.iter().any(|m| m == word))
        })
    }
}

#[derive(Debug)]
enum Expr {
    Word(String),
    Not(Box<Self>),
    And(Vec<Self>),
    Or(Vec<Self>),
}

impl Expr {
    fn eval(&self, matches: &impl Fn(&str) -> bool) -> bool {
        match self {
            Self::Word(word) => matches(word),
            Self::Not(expr) => !expr.eval(matches),
            Self::And(terms) => terms.iter().all(|term| term.eval(matches)),
            Self::Or(terms) => terms.iter().any(|term| term.eval(matches)),
        }
    }
}

fn parse(flag: &str, input: Option<&str>) -> Result<Option<Expr>, String> {
    let Some(input) = input.filter(|s| !s.trim().is_empty()) else {
        return Ok(None);
    };
    let spaced = input.replace('(', " ( ").replace(')', " ) ");
    let mut parser = Parser {
        tokens: spaced.split_whitespace().peekable(),
        ignore_case: flag == "-k",
    };
    let expr = parser
        .or(0)
        .map_err(|e| format!("invalid {flag} expression {input:?}: {e}"))?;
    if let Some(token) = parser.tokens.next() {
        return Err(format!(
            "invalid {flag} expression {input:?}: unexpected {token:?}"
        ));
    }
    Ok(Some(expr))
}

struct Parser<'a> {
    tokens: Peekable<SplitWhitespace<'a>>,
    ignore_case: bool,
}

impl Parser<'_> {
    fn or(&mut self, depth: usize) -> Result<Expr, String> {
        let first = self.and(depth)?;
        if self.tokens.peek() != Some(&"or") {
            return Ok(first);
        }
        let mut terms = vec![first];
        while self.tokens.next_if_eq(&"or").is_some() {
            terms.push(self.and(depth)?);
        }
        Ok(Expr::Or(terms))
    }

    fn and(&mut self, depth: usize) -> Result<Expr, String> {
        let first = self.factor(depth)?;
        if self.tokens.peek() != Some(&"and") {
            return Ok(first);
        }
        let mut terms = vec![first];
        while self.tokens.next_if_eq(&"and").is_some() {
            terms.push(self.factor(depth)?);
        }
        Ok(Expr::And(terms))
    }

    fn factor(&mut self, depth: usize) -> Result<Expr, String> {
        if depth > 128 {
            return Err("expression nested too deeply".into());
        }
        match self.tokens.next() {
            Some("not") => Ok(Expr::Not(Box::new(self.factor(depth + 1)?))),
            Some("(") => {
                let expr = self.or(depth + 1)?;
                self.tokens.next_if_eq(&")").ok_or("expected ')'")?;
                Ok(expr)
            }
            None | Some(")" | "and" | "or") => Err("expected a name, 'not' or '('".into()),
            Some(word) => {
                if !word
                    .chars()
                    .all(|c| c.is_alphanumeric() || r"_:+-.[]\/".contains(c))
                {
                    return Err(format!("invalid name {word:?}"));
                }
                Ok(Expr::Word(if self.ignore_case {
                    word.to_lowercase()
                } else {
                    word.into()
                }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_keyword_substrings_and_exact_markers() {
        let filter = TestFilter::parse(Some("auth and not logout"), Some("not slow")).unwrap();
        assert!(filter.matches("test_auth.py::test_login", &[], &["slowish".into()]));
        assert!(!filter.matches("test_auth.py::test_login", &[], &["slow".into()]));
        assert!(!filter.matches("test_auth.py::test_logout", &[], &[]));
    }

    #[test]
    fn rejects_incomplete_and_trailing_expressions() {
        for expr in [
            "a and", "(a or b", "a)", "()", "not", "a b", "and b", "a && b",
        ] {
            assert!(TestFilter::parse(Some(expr), None).is_err(), "{expr}");
            assert!(TestFilter::parse(None, Some(expr)).is_err(), "{expr}");
        }
    }
}
