use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenClass {
    Fn,
    Ret,
    Let,
    // types
    Bool,
    Char,
    U8,
    I8,
    U16,
    I16,
    U32,
    I32,
    U64,
    I64,
    // conditional
    If,
    Else,
    For,
    In,
    While,
    // interpunction . , : ;
    Dot,
    DotDot,
    DotDotEq,
    Comma,
    Colon,
    SemiColon,
    // Parentheses ()
    LeftParen,
    RightParen,
    // brackets []
    LeftBracket,
    RightBracket,
    // braces {}
    LeftBrace,
    RightBrace,
    // stuff
    Ident,
    Float,
    Int,
    Strn,
    True,
    False,
    // operands
    Add,
    Sub,
    Star, // Mul, pointer or dereference
    Div,
    Rem,
    And,
    Or,
    Shr,
    Shl,
    BinAnd,
    BinOr,
    BinNot,
    Not,
    Assign,
    Eq,
    Neq,
    Grt,
    Less,
    EqGrt,
    EqLess,
    // End of File
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    line_num: usize,
    pub class: TokenClass,
    lexeme: String,
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Token {
    pub fn exact(class: TokenClass, lexeme: &str, line_num: usize) -> Token {
        Token {
            line_num,
            class,
            lexeme: lexeme.to_string(),
        }
    }
    pub fn new(class: TokenClass, line_num: usize) -> Token {
        Token {
            line_num,
            class,
            lexeme: String::new(),
        }
    }
    pub fn try_from_char(c: char, line_num: usize) -> Option<Token> {
        use TokenClass::*;
        Some(Token {
            line_num,
            class: match c {
                // ops
                '+' => Add,
                '-' => Sub,
                '*' => Star,
                '/' => Div,
                '%' => Rem,
                '!' => Not,
                '~' => BinNot,
                // interpuction
                ',' => Comma,
                ':' => Colon,
                ';' => SemiColon,
                // brackets
                '(' => LeftParen,
                ')' => RightParen,
                '{' => LeftBrace,
                '}' => RightBrace,
                '[' => LeftBracket,
                ']' => RightBracket,
                _ => return None,
            },
            lexeme: c.to_string(),
        })
    }
    pub fn from_str(s: &str, line_num: usize) -> Token {
        use TokenClass::*;
        Token {
            line_num,
            class: match s {
                "fn" => Fn,
                "ret" => Ret,
                "let" => Let,
                "bool" => Bool,
                "char" => Char,
                "u8" => U8,
                "i8" => I8,
                "u16" => U16,
                "i16" => I16,
                "u32" => U32,
                "i32" => I32,
                "u64" => U64,
                "i64" => I64,
                "if" => If,
                "else" => Else,
                "for" => For,
                "in" => In,
                "while" => While,
                "true" => True,
                "false" => False,
                _ => Ident,
            },
            lexeme: s.to_string(),
        }
    }
}
