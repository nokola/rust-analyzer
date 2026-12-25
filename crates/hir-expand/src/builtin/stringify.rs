//! The text of `stringify!()`, with the spaces that rustc puts between the tokens: `a+b ,c` is
//! `"a+b, c"`.
//!
//! Follows [`rustc_ast_pretty`](https://github.com/rust-lang/rust/blob/1.100.0/compiler/rustc_ast_pretty/src/pprust/state.rs),
//! without its line breaks in a long text.

use span::{Edition, Span};
use syntax::SyntaxKind;

use crate::tt::{
    Delimiter, DelimiterKind, Ident, IdentKind, Leaf, Punct, Spacing, TokenTreesView, TtElement,
};

/// The operators of more than one character, the longest first.
const LONG_OPERATORS: [&str; 25] = [
    "<<=", ">>=", "...", "..=", "::", "->", "<-", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=",
    "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<", ">>", "..",
];

/// A token as rustc counts them, or a group with everything in it.
struct Printed {
    text: String,
    kind: Kind,
    first: Span,
    last: Span,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Ident { is_reserved: bool },
    Operator,
    Literal,
    Group(DelimiterKind),
}

/// The text of these tokens.
pub fn stringify(tokens: TokenTreesView<'_>) -> String {
    let tokens = printed(tokens);
    let mut text = String::new();
    for (index, token) in tokens.iter().enumerate() {
        if index > 0 && needs_space(&tokens[index - 1], token) {
            text.push(' ');
        }
        text.push_str(&token.text);
    }
    text
}

fn printed(tokens: TokenTreesView<'_>) -> Vec<Printed> {
    let mut printed = Vec::with_capacity(tokens.len());
    let mut puncts = Vec::new();
    for token in tokens.iter() {
        if !matches!(token, TtElement::Leaf(Leaf::Punct(_))) {
            push_operators(&mut printed, &mut puncts);
        }
        match token {
            TtElement::Leaf(Leaf::Punct(punct)) => {
                puncts.push(punct);
                if punct.spacing != Spacing::Joint {
                    push_operators(&mut printed, &mut puncts);
                }
            }
            TtElement::Leaf(Leaf::Ident(ident)) => push_ident(&mut printed, &ident),
            TtElement::Leaf(Leaf::Literal(literal)) => printed.push(Printed {
                text: literal.to_string(),
                kind: Kind::Literal,
                first: literal.span,
                last: literal.span,
            }),
            TtElement::Subtree(subtree, inside) => {
                printed.push(group(subtree.delimiter, inside.remaining()))
            }
        }
    }
    push_operators(&mut printed, &mut puncts);
    printed
}

/// Joins puncts to operators: `&&&` is `&&` and `&`.
fn push_operators(printed: &mut Vec<Printed>, puncts: &mut Vec<Punct>) {
    let chars: String = puncts.iter().map(|punct| punct.char).collect();
    let mut at = 0;
    while at < puncts.len() {
        // Every punct is one byte long.
        let long = LONG_OPERATORS.iter().find(|operator| chars[at..].starts_with(**operator));
        let end = at + long.map_or(1, |operator| operator.len());
        printed.push(Printed {
            text: chars[at..end].to_owned(),
            kind: Kind::Operator,
            first: puncts[at].span,
            last: puncts[end - 1].span,
        });
        at = end;
    }
    puncts.clear();
}

fn push_ident(printed: &mut Vec<Printed>, ident: &Ident) {
    // A lifetime comes as `'` and its name.
    if let Some(quote) = printed.last_mut()
        && quote.kind == Kind::Operator
        && quote.text == "'"
    {
        quote.text.push_str(ident.sym.as_str());
        quote.kind = Kind::Literal;
        quote.last = ident.span;
        return;
    }
    let is_reserved = ident.kind != IdentKind::Raw
        && SyntaxKind::from_keyword(ident.sym.as_str(), Edition::LATEST).is_some();
    printed.push(Printed {
        text: ident.to_string(),
        kind: Kind::Ident { is_reserved },
        first: ident.span,
        last: ident.span,
    });
}

fn group(delimiter: Delimiter, inside: TokenTreesView<'_>) -> Printed {
    let (first, last) = (delimiter.open, delimiter.close);
    // `mbe` puts parentheses around some fragments that nobody wrote. Both are at the same place.
    let is_written = first != last;
    let text = stringify(inside);
    let text = match delimiter.kind {
        DelimiterKind::Parenthesis if is_written => format!("({text})"),
        DelimiterKind::Parenthesis | DelimiterKind::Invisible => text,
        DelimiterKind::Bracket => format!("[{text}]"),
        DelimiterKind::Brace => match inside.first_span() {
            Some(next) if !is_side_by_side(first, next) => format!("{{ {text} }}"),
            _ => format!("{{{text}}}"),
        },
    };
    let kind = if is_written { delimiter.kind } else { DelimiterKind::Invisible };
    Printed { text, kind: Kind::Group(kind), first, last }
}

/// Whether nothing is between two tokens in the source. What the definition of a macro puts
/// together does not count.
fn is_side_by_side(left: Span, right: Span) -> bool {
    left.ctx.is_root()
        && right.ctx.is_root()
        && left.anchor == right.anchor
        && left.range.end() == right.range.start()
}

fn needs_space(left: &Printed, right: &Printed) -> bool {
    let is_ident = |token: &Printed| matches!(token.kind, Kind::Ident { .. });
    if is_side_by_side(left.last, right.first) {
        return is_ident(left) && is_ident(right);
    }
    match (left.kind, right.kind) {
        // `x.y`
        (Kind::Operator, kind) if left.text == "." && kind != Kind::Operator => false,
        // `$e`
        (Kind::Operator, Kind::Ident { .. }) if left.text == "$" => false,
        // `x,` `x;` `x.y`
        (kind, Kind::Operator)
            if kind != Kind::Operator && [",", ";", "."].contains(&right.text.as_str()) =>
        {
            false
        }
        // `println!`, but `if !x`
        (Kind::Ident { is_reserved: false }, Kind::Operator) if right.text == "!" => false,
        // `f(3)`, but `let (a, b)`
        (Kind::Ident { is_reserved }, Kind::Group(DelimiterKind::Parenthesis)) => {
            is_reserved && !["fn", "Self", "pub"].contains(&left.text.as_str())
        }
        // `#[derive]`
        (Kind::Operator, Kind::Group(DelimiterKind::Bracket)) if left.text == "#" => false,
        _ => true,
    }
}
