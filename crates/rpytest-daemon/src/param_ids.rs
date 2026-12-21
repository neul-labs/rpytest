//! Exact pytest parametrize IDs for literal arguments.
//!
//! pytest builds a parametrized test's ID from each argument value
//! (`_pytest.python.IdMaker`). This module reproduces that only where the
//! result is certain from the source text alone: string, bytes, number,
//! boolean and `None` literals, literal containers (which pytest names
//! `<argname><index>`), lambdas, `ids=` lists and `pytest.param(id=...)`.
//! Anything else (names, calls, f-strings, duplicate IDs, ...) returns `None`
//! so the caller can ask pytest to collect the file instead of guessing.

use rustpython_ast::{self as ast};

/// One parameter set of a `parametrize` call: the final ID and the names of
/// marks attached through `pytest.param(marks=...)`.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamSetId {
    pub id: String,
    pub values: Vec<String>,
    pub marks: Vec<String>,
}

/// Argument names and parameter set IDs of one `parametrize` call.
#[derive(Debug, Clone, PartialEq)]
pub struct ExactParametrize {
    pub argnames: Vec<String>,
    pub sets: Vec<ParamSetId>,
}

/// Escape a string the way pytest's `ascii_escaped` does:
/// `val.encode("unicode_escape").decode("ascii")`, then non-printable ASCII
/// as `\xNN`.
pub fn ascii_escaped_str(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            ' '..='~' => out.push(ch),
            c if (c as u32) < 0x100 => out.push_str(&format!("\\x{:02x}", c as u32)),
            c if (c as u32) < 0x10000 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push_str(&format!("\\U{:08x}", c as u32)),
        }
    }
    out
}

/// Escape bytes the way pytest's `ascii_escaped` does:
/// `val.decode("ascii", "backslashreplace")`, then non-printable ASCII as
/// `\xNN` (with `\t`, `\n`, `\r` kept short). Backslashes are not doubled.
pub fn ascii_escaped_bytes(value: &[u8]) -> String {
    let mut out = String::with_capacity(value.len());
    for &byte in value {
        match byte {
            b'\t' => out.push_str("\\t"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b' '..=b'~' => out.push(byte as char),
            _ => out.push_str(&format!("\\x{:02x}", byte)),
        }
    }
    out
}

/// Format a float like Python's `repr(float)`: the shortest round-trip
/// digits, positional for exponents from -4 to 15, scientific otherwise.
pub fn python_float_repr(value: f64) -> String {
    if value.is_nan() {
        return "nan".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    // Rust's `{:e}` prints the shortest round-trip digits, e.g. `1.5e-7`.
    let formatted = format!("{:e}", value.abs());
    let (mantissa, exponent) = formatted
        .split_once('e')
        .expect("LowerExp output always has an exponent");
    let exponent: i32 = exponent.parse().expect("LowerExp exponent is an integer");
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();

    let body = if (-4..16).contains(&exponent) {
        let point = exponent + 1;
        if point <= 0 {
            format!("0.{}{}", "0".repeat((-point) as usize), digits)
        } else if point as usize >= digits.len() {
            format!("{}{}.0", digits, "0".repeat(point as usize - digits.len()))
        } else {
            let (int_part, frac_part) = digits.split_at(point as usize);
            format!("{}.{}", int_part, frac_part)
        }
    } else {
        let (first, rest) = digits.split_at(1);
        let mantissa = if rest.is_empty() {
            first.to_string()
        } else {
            format!("{}.{}", first, rest)
        };
        let exp_sign = if exponent < 0 { '-' } else { '+' };
        format!("{}e{}{:02}", mantissa, exp_sign, exponent.abs())
    };
    format!("{}{}", sign, body)
}

/// An explicit ID is used verbatim only when escaping cannot change it.
/// pytest versions differ in whether they escape `pytest.param(id=...)`, so
/// IDs with non-printable or non-ASCII characters or backslashes are left to
/// pytest.
fn is_escape_stable(id: &str) -> bool {
    id.bytes().all(|b| (b' '..=b'~').contains(&b) && b != b'\\')
}

/// What pytest's `_idval` would produce for a value, if certain.
/// `argname` and `idx` are used for values pytest names `<argname><idx>`.
/// Longest str or bytes value whose ID is the escaped value in every pytest
/// version.
const LONG_STR_LIMIT: usize = 100;

fn idval(expr: &ast::Expr, argname: &str, idx: usize) -> Option<String> {
    match expr {
        ast::Expr::Constant(constant) => match &constant.value {
            // Newer pytest (9.2 here) replaces values over 100 characters with
            // `<argname><idx>` by default (`parametrize_long_str_id_strategy`);
            // older versions keep them, so such IDs are left to pytest.
            ast::Constant::Str(s) if s.chars().count() > LONG_STR_LIMIT => None,
            ast::Constant::Bytes(b) if b.len() > LONG_STR_LIMIT => None,
            ast::Constant::Str(s) => Some(ascii_escaped_str(s)),
            ast::Constant::Bytes(b) => Some(ascii_escaped_bytes(b)),
            ast::Constant::Int(n) => Some(n.to_string()),
            ast::Constant::Float(f) => Some(python_float_repr(*f)),
            ast::Constant::Bool(b) => Some(if *b { "True" } else { "False" }.to_string()),
            ast::Constant::None => Some("None".to_string()),
            // `...` is an object without a usable name.
            ast::Constant::Ellipsis => Some(format!("{}{}", argname, idx)),
            _ => None,
        },
        ast::Expr::UnaryOp(unary) => {
            let ast::Expr::Constant(constant) = unary.operand.as_ref() else {
                return None;
            };
            match (&unary.op, &constant.value) {
                (ast::UnaryOp::USub, ast::Constant::Int(n)) => {
                    let text = n.to_string();
                    Some(if text == "0" {
                        text
                    } else {
                        format!("-{}", text)
                    })
                }
                (ast::UnaryOp::USub, ast::Constant::Float(f)) => Some(python_float_repr(-*f)),
                (ast::UnaryOp::UAdd, ast::Constant::Int(n)) => Some(n.to_string()),
                (ast::UnaryOp::UAdd, ast::Constant::Float(f)) => Some(python_float_repr(*f)),
                _ => None,
            }
        }
        // Containers have no ID of their own; pytest uses the argument name.
        ast::Expr::List(_)
        | ast::Expr::Tuple(_)
        | ast::Expr::Dict(_)
        | ast::Expr::Set(_)
        | ast::Expr::ListComp(_)
        | ast::Expr::SetComp(_)
        | ast::Expr::DictComp(_) => Some(format!("{}{}", argname, idx)),
        // A lambda's __name__.
        ast::Expr::Lambda(_) => Some("<lambda>".to_string()),
        _ => None,
    }
}

/// An entry of an `ids=` list: a string is escaped, numbers and booleans are
/// converted with `str()`, `None` means "generate the ID".
enum ListedId {
    Explicit(String),
    Generate,
}

fn listed_id(expr: &ast::Expr) -> Option<ListedId> {
    match expr {
        ast::Expr::Constant(constant) => match &constant.value {
            ast::Constant::None => Some(ListedId::Generate),
            ast::Constant::Str(s) if is_escape_stable(s) => Some(ListedId::Explicit(s.clone())),
            ast::Constant::Int(n) => Some(ListedId::Explicit(n.to_string())),
            ast::Constant::Float(f) => Some(ListedId::Explicit(python_float_repr(*f))),
            ast::Constant::Bool(b) => Some(ListedId::Explicit(
                if *b { "True" } else { "False" }.to_string(),
            )),
            _ => None,
        },
        _ => None,
    }
}

fn sequence_elts(expr: &ast::Expr) -> Option<&[ast::Expr]> {
    match expr {
        ast::Expr::List(list) => Some(&list.elts),
        ast::Expr::Tuple(tuple) => Some(&tuple.elts),
        _ => None,
    }
}

/// `pytest.param` or `param` (as in `from pytest import param`).
fn is_pytest_param(func: &ast::Expr) -> bool {
    match func {
        ast::Expr::Name(name) => name.id.as_str() == "param",
        ast::Expr::Attribute(attr) => {
            attr.attr.as_str() == "param"
                && matches!(attr.value.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "pytest")
        }
        _ => false,
    }
}

fn mark_names(expr: &ast::Expr, out: &mut Vec<String>) {
    match expr {
        ast::Expr::List(list) => list.elts.iter().for_each(|e| mark_names(e, out)),
        ast::Expr::Tuple(tuple) => tuple.elts.iter().for_each(|e| mark_names(e, out)),
        ast::Expr::Call(call) => mark_names(&call.func, out),
        ast::Expr::Attribute(attr) => out.push(attr.attr.to_string()),
        _ => {}
    }
}

fn value_text(expr: &ast::Expr, id: &str) -> String {
    match expr {
        ast::Expr::Constant(constant) => match &constant.value {
            ast::Constant::Str(s) => s.clone(),
            _ => id.to_string(),
        },
        _ => id.to_string(),
    }
}

fn parse_argnames(expr: &ast::Expr) -> Option<Vec<String>> {
    match expr {
        ast::Expr::Constant(ast::ExprConstant {
            value: ast::Constant::Str(s),
            ..
        }) => Some(
            s.split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_string)
                .collect(),
        ),
        _ => sequence_elts(expr)?
            .iter()
            .map(|e| match e {
                ast::Expr::Constant(ast::ExprConstant {
                    value: ast::Constant::Str(s),
                    ..
                }) => Some(s.trim().to_string()),
                _ => None,
            })
            .collect(),
    }
}

/// Compute pytest's IDs for a `parametrize(...)` call, or `None` when they
/// cannot be known without running pytest.
pub fn exact_parametrize(call: &ast::ExprCall) -> Option<ExactParametrize> {
    let mut argnames_expr = call.args.first();
    let mut argvalues_expr = call.args.get(1);
    let mut ids_expr = call.args.get(3);
    if call.args.len() > 5 {
        return None;
    }
    for keyword in &call.keywords {
        match keyword.arg.as_deref() {
            Some("argnames") => argnames_expr = Some(&keyword.value),
            Some("argvalues") => argvalues_expr = Some(&keyword.value),
            Some("ids") => ids_expr = Some(&keyword.value),
            // These do not change IDs.
            Some("indirect") | Some("scope") => {}
            _ => return None,
        }
    }

    let argnames = parse_argnames(argnames_expr?)?;
    if argnames.is_empty() {
        return None;
    }
    let values = sequence_elts(argvalues_expr?)?;
    // An empty list gives a single `NOTSET` test whose ID depends on settings.
    if values.is_empty() {
        return None;
    }

    let listed_ids: Option<Vec<ListedId>> = match ids_expr {
        None => None,
        Some(ast::Expr::Constant(ast::ExprConstant {
            value: ast::Constant::None,
            ..
        })) => None,
        Some(expr) => {
            let entries = sequence_elts(expr)?;
            if entries.len() != values.len() {
                return None;
            }
            Some(entries.iter().map(listed_id).collect::<Option<Vec<_>>>()?)
        }
    };

    let mut sets = Vec::with_capacity(values.len());
    for (idx, value) in values.iter().enumerate() {
        let mut explicit_id: Option<String> = None;
        let mut marks = Vec::new();
        let set_values: Vec<&ast::Expr> = match value {
            ast::Expr::Call(param) if is_pytest_param(&param.func) => {
                for keyword in &param.keywords {
                    match keyword.arg.as_deref() {
                        Some("id") => match &keyword.value {
                            ast::Expr::Constant(ast::ExprConstant {
                                value: ast::Constant::Str(s),
                                ..
                            }) if is_escape_stable(s) => explicit_id = Some(s.clone()),
                            ast::Expr::Constant(ast::ExprConstant {
                                value: ast::Constant::None,
                                ..
                            }) => {}
                            _ => return None,
                        },
                        Some("marks") => mark_names(&keyword.value, &mut marks),
                        _ => return None,
                    }
                }
                if param
                    .args
                    .iter()
                    .any(|a| matches!(a, ast::Expr::Starred(_)))
                {
                    return None;
                }
                param.args.iter().collect()
            }
            _ if argnames.len() == 1 => vec![value],
            _ => sequence_elts(value)?.iter().collect(),
        };
        if set_values.len() != argnames.len()
            || set_values
                .iter()
                .any(|v| matches!(v, ast::Expr::Starred(_)))
        {
            return None;
        }

        let listed = listed_ids.as_ref().map(|ids| &ids[idx]);
        let id = match (explicit_id, listed) {
            (Some(id), _) => id,
            (None, Some(ListedId::Explicit(id))) => id.clone(),
            _ => set_values
                .iter()
                .zip(&argnames)
                .map(|(v, name)| idval(v, name, idx))
                .collect::<Option<Vec<_>>>()?
                .join("-"),
        };
        let texts = set_values.iter().map(|v| value_text(v, &id)).collect();
        sets.push(ParamSetId {
            id,
            values: texts,
            marks,
        });
    }

    // pytest makes duplicate IDs unique with suffixes whose form changed
    // between versions, so leave duplicates to pytest.
    let mut seen = std::collections::HashSet::new();
    if !sets.iter().all(|set| seen.insert(set.id.as_str())) {
        return None;
    }

    Some(ExactParametrize { argnames, sets })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustpython_parser::Parse;

    fn parametrize(src: &str) -> Option<ExactParametrize> {
        let expr = ast::Expr::parse(src, "<test>").expect("valid expression");
        match expr {
            ast::Expr::Call(call) => exact_parametrize(&call),
            _ => panic!("not a call"),
        }
    }

    fn ids(src: &str) -> Option<Vec<String>> {
        parametrize(src).map(|p| p.sets.into_iter().map(|s| s.id).collect())
    }

    // Expected IDs below were taken from `pytest --collect-only -q` (pytest 9.2).

    #[test]
    fn long_strings_are_not_truncated() {
        let long = "a".repeat(40);
        assert_eq!(
            ids(&format!("parametrize('s', ['{}'])", long)),
            Some(vec![long])
        );
    }

    #[test]
    fn non_ascii_is_escaped_like_pytest() {
        assert_eq!(
            ids("parametrize('s', ['héllo', '日本', '😀'])"),
            Some(vec![
                "h\\xe9llo".to_string(),
                "\\u65e5\\u672c".to_string(),
                "\\U0001f600".to_string()
            ])
        );
    }

    #[test]
    fn brackets_slashes_and_colons_are_kept() {
        assert_eq!(
            ids("parametrize('s', ['a[b]c', 'x/y::z', 'https://example.com/x'])"),
            Some(vec![
                "a[b]c".to_string(),
                "x/y::z".to_string(),
                "https://example.com/x".to_string()
            ])
        );
    }

    #[test]
    fn control_characters_backslashes_and_empty_strings() {
        assert_eq!(
            ids(r"parametrize('s', ['tab\there', 'back\\slash', '', 'q\'\x22'])"),
            Some(vec![
                "tab\\there".to_string(),
                "back\\\\slash".to_string(),
                String::new(),
                "q'\"".to_string()
            ])
        );
        assert_eq!(
            ids(r"parametrize('b', [b'by\xfftes', b'a\\b'])"),
            Some(vec!["by\\xfftes".to_string(), "a\\b".to_string()])
        );
    }

    #[test]
    fn numbers_booleans_and_none() {
        assert_eq!(
            ids(
                "parametrize('v', [1.0, 1e-05, 1e16, 123456789012345678.0, 0.1, -2.5, \
                 10**0, 100000000000000000000, -0, 0x1F, True, None, 0.0001, 1e15])"
            ),
            None,
            "a binary operation is not a literal"
        );
        assert_eq!(
            ids(
                "parametrize('v', [1.0, 1e-05, 1e16, 123456789012345678.0, 0.1, -2.5, \
                 100000000000000000000, -0, 0x1F, True, None, 0.0001, 1e15, -0.0])"
            ),
            Some(
                [
                    "1.0",
                    "1e-05",
                    "1e+16",
                    "1.2345678901234568e+17",
                    "0.1",
                    "-2.5",
                    "100000000000000000000",
                    "0",
                    "31",
                    "True",
                    "None",
                    "0.0001",
                    "1000000000000000.0",
                    "-0.0"
                ]
                .iter()
                .map(|s| s.to_string())
                .collect()
            )
        );
    }

    #[test]
    fn objects_use_the_argument_name_and_index() {
        assert_eq!(
            ids("parametrize('v', [[1], {'a': 1}, (1, 2), {1}, ..., lambda: 1])"),
            Some(
                ["v0", "v1", "v2", "v3", "v4", "<lambda>"]
                    .iter()
                    .map(|s| s.to_string())
                    .collect()
            )
        );
        // Names and calls could be anything: leave them to pytest.
        assert_eq!(ids("parametrize('v', [object(), len])"), None);
        assert_eq!(ids("parametrize('v', VALUES)"), None);
        assert_eq!(ids("parametrize('v', [f'x{y}'])"), None);
    }

    #[test]
    fn several_argnames() {
        assert_eq!(
            ids("parametrize('a, b', [(1, [2]), ('x', None)])"),
            Some(vec!["1-b0".to_string(), "x-None".to_string()])
        );
        assert_eq!(
            ids("parametrize(['a', 'b'], [[1, 2]])"),
            Some(vec!["1-2".to_string()])
        );
        // Wrong arity is an error in pytest.
        assert_eq!(ids("parametrize('a,b', [(1, 2, 3)])"), None);
    }

    #[test]
    fn ids_list() {
        assert_eq!(
            ids("parametrize('x', [1, 2, 3], ids=['one', None, 3])"),
            Some(vec!["one".to_string(), "2".to_string(), "3".to_string()])
        );
        assert_eq!(
            ids("parametrize('x', [1, 2], False, ('a/b', 'c[d]'))"),
            Some(vec!["a/b".to_string(), "c[d]".to_string()])
        );
        // Non-ASCII, backslashes, callables and wrong lengths go to pytest.
        assert_eq!(ids("parametrize('x', [1], ids=['dré'])"), None);
        assert_eq!(ids(r"parametrize('x', [1], ids=['a\\b'])"), None);
        assert_eq!(ids("parametrize('x', [1], ids=str)"), None);
        assert_eq!(ids("parametrize('x', [1, 2], ids=['a'])"), None);
    }

    #[test]
    fn pytest_param_ids_and_marks() {
        let result = parametrize(
            "parametrize('a,b', [pytest.param(3, 4, id='custom'), \
             pytest.param('p', 'q', id='x/y[z]', marks=pytest.mark.slow), \
             param(5, 6, marks=[pytest.mark.skip(reason='r'), pytest.mark.xfail])])",
        )
        .unwrap();
        let set_ids: Vec<_> = result.sets.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(set_ids, ["custom", "x/y[z]", "5-6"]);
        assert_eq!(result.sets[1].marks, ["slow"]);
        assert_eq!(result.sets[2].marks, ["skip", "xfail"]);
        assert_eq!(ids("parametrize('a', [pytest.param(1, id='dré')])"), None);
    }

    #[test]
    fn duplicates_and_empty_lists_go_to_pytest() {
        assert_eq!(ids("parametrize('x', [1, 1])"), None);
        assert_eq!(ids("parametrize('x', [1, 2], ids=['a', 'a'])"), None);
        assert_eq!(ids("parametrize('x', [])"), None);
    }

    #[test]
    fn float_repr_matches_python() {
        for (value, expected) in [
            (0.0, "0.0"),
            (1.5, "1.5"),
            (100.0, "100.0"),
            (1e-4, "0.0001"),
            (1e-5, "1e-05"),
            (1.5e-7, "1.5e-07"),
            (1e16, "1e+16"),
            (1.25e100, "1.25e+100"),
            (9999999999999998.0, "9999999999999998.0"),
            (f64::INFINITY, "inf"),
            (-1.0, "-1.0"),
        ] {
            assert_eq!(python_float_repr(value), expected, "{value}");
        }
    }
}
