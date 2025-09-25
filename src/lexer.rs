use crate::token::{Token, TokenClass};
use itertools::Itertools;

macro_rules! next_if_match {
    (
        $iter:expr,
        {$($match_pat:pat => $match_expr:expr),+},
        _ => $default_expr:expr
    ) => {
        $iter.next_if_map(|n| match n{
            $($match_pat => Ok($match_expr)),+,
            _ => Err(n),
        })
        .unwrap_or($default_expr)
    };
}

pub fn lex(chars: impl Iterator<Item = char>) -> Vec<Token> {
    let mut line = 0;
    let mut tokens = Vec::new();
    let mut chars = chars.peekable();
    let mut ident = String::new();

    use TokenClass::*;

    while let Some(c) = chars.next() {
        match c {
            // comment
            '#' => {
                chars.peeking_take_while(|&x| x != '\n');
            }
            // whitespace
            ' ' | '\t' => {
                if !ident.is_empty() {
                    tokens.push(Token::from_str(&ident, line));
                }
            }
            '.' => {
                let mut class = next_if_match!(chars, {'.' => DotDot}, _ => Dot);
                // DOTO: remove if ranges will not be used
                if class == DotDot && chars.next_if_eq(&'=').is_some() {
                    class = DotDotEq;
                }
                tokens.push(Token::new(class, line))
            }
            '=' => tokens.push(Token::new(
                next_if_match!(chars, {'=' => Eq}, _ => Assign),
                line,
            )),
            '<' => {
                tokens.push(Token::new(
                    next_if_match!(chars, {'<' => Shl, '=' => EqLess}, _ => Less),
                    line,
                ));
            }
            '>' => {
                tokens.push(Token::new(
                    next_if_match!(chars, {'>' => Shr, '=' => EqGrt}, _ => Grt),
                    line,
                ));
            }
            '&' => {
                tokens.push(Token::new(
                    next_if_match!(chars, {'&' => And}, _ => BinAnd),
                    line,
                ));
            }
            '|' => {
                tokens.push(Token::new(
                    next_if_match!(chars, {'|' => Or}, _ => BinOr),
                    line,
                ));
            }
            '\n' => line += 1,
            _ => {
                if let Some(token) = Token::try_from_char(c, line) {
                    tokens.push(token);
                } else {
                    ident.push(c)
                }
            }
        }
    }

    todo!()
}
