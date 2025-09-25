use std::{fmt::Display, string::ParseError};

use crate::{
    node::{Expr, Range, Stmt, VarDecl},
    token::{Token, TokenClass},
};

#[derive(Debug, Clone)]
enum ParserError {
    ExpectedStatement(Token),
    EndOfFile,
    Generic(String),
}
impl Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

pub struct Parser<'a> {
    tokens: &'a Vec<Token>,
    current: usize,
}
type ParserResult<T> = Result<T, ParserError>;
use TokenClass::*;
impl<'a> Parser<'a> {
    pub fn new(tokens: &'a Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }
    pub fn parse(&mut self) -> ParserResult<Stmt> {
        let mut statements = Vec::new();

        while !self.is_end() {
            statements.push(self.parse_statement()?);
        }
        Ok(Stmt::Block(statements))
    }

    fn parse_expression(&self) -> ParserResult<Expr> {
        todo!()
    }
    fn parse_statement(&mut self) -> ParserResult<Stmt> {
        if self.matches_class(For)? {
            self.parse_for()
        } else if self.matches_class(If)? {
            self.parse_if()
        } else if self.matches_class(Ret)? {
            self.parse_ret()
        } else if self.matches_class(While)? {
            self.parse_while()
        } else if self.matches_class(LeftBrace)? {
            Ok(Stmt::Block(self.parse_block()?))
        } else {
            Err(ParserError::ExpectedStatement(
                self.peek().cloned().unwrap_or(Token::new(Eof)),
            ))
        }
    }

    fn previous(&self) -> ParserResult<&Token> {
        self.tokens
            .get(self.current - 1)
            .ok_or(ParserError::EndOfFile)
    }
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.current)
    }
    fn peek_nth(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.current + offset)
    }
    fn advance(&mut self) -> ParserResult<&Token> {
        if !self.is_end() {
            self.current += 1;
        }
        self.previous()
    }
    fn advance_n(&mut self, n: usize) -> ParserResult<&Token> {
        for _ in 0..n - 1 {
            self.advance();
        }
        self.advance();
    }
    fn check(&self, class: TokenClass) -> bool {
        self.peek().is_some_and(|t| t.class == class)
    }
    fn check_nth(&self, n: usize, class: TokenClass) -> bool {
        self.peek_nth(n).is_some_and(|t| t.class == class)
    }
    fn consume(&mut self, class: TokenClass, err: &str) -> ParserResult<&Token> {
        if self.check(class) {
            return Ok(self.advance()?);
        }
        Err(ParserError::Generic(err.to_string()))
    }
    fn is_end(&self) -> bool {
        self.peek().is_none()
    }
    fn matches_class(&mut self, class: TokenClass) -> ParserResult<bool> {
        if self.check(class) {
            self.advance()?;
            return Ok(true);
        }
        Ok(false)
    }
    fn matches_consecutive_classes<const N: usize>(
        &mut self,
        classes: [TokenClass; N],
    ) -> ParserResult<bool> {
        for (offset, class) in classes.iter().enumerate() {
            if !self.check_nth(offset, class) {
                return Ok(false);
            }
        }
        self.advance_n(N)?;
        Ok(true)
    }

    fn match_class(&mut self, class: TokenClass) -> ParserResult<Option<&Token>> {
        if self.check(class) {
            self.advance()?;
            return self.previous().map(|t| Some(t));
        }
        Ok(None)
    }

    fn parse_for(&mut self) -> Result<Stmt, ParserError> {
        // let var = self.parse_var_decl()?;
        // self.consume(In, "Expected 'in' after identifier in 'for' statement.")?;
        // let range = self.parse_range()?;
        // self.consume(LeftBrace, "Expceted '{' after ")?;
        // let body = self.parse_block()?;
        // Ok(Stmt::For { var, range, body })
        todo!("C for or rust for?")
    }
    fn parse_if_case(&mut self) -> ParserResult<(Expr, Vec<Stmt>)> {
        let expr = self.parse_expression()?;
        self.consume(RightBrace, "Expected '{' after if condition.")?;
        let block = self.parse_block()?;
        Ok((expr, block))
    }
    fn parse_if(&mut self) -> ParserResult<Stmt> {
        let mut cases = vec![self.parse_if_case()?];
        while self.matches_consecutive_classes([Else, If])? {
            cases.push(self.parse_if_case()?);
        }
        let default_case = if self.matches_class(Else)? {
            self.consume(RightBrace, "Expected '{' after 'else'.")?;
            Some(self.parse_block()?)
        } else {
            None
        };

        Ok(Stmt::If(cases, default_case))
    }

    fn parse_ret(&mut self) -> Result<Stmt, ParserError> {
        Ok(Stmt::Return(if !self.check(SemiColon) {
            Some(self.parse_expression()?)
        } else {
            None
        }))
    }

    fn parse_while(&mut self) -> Result<Stmt, ParserError> {
        let condition = self.parse_expression()?;
        self.consume(
            LeftBrace,
            "Expected '{' after expression in 'while' statement.",
        )?;
        Ok(Stmt::While {
            condition,
            body: self.parse_block()?,
        })
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, ParserError> {
        let mut statemnts = Vec::new();
        while !self.check(RightBrace) {
            statemnts.push(self.parse_statement()?);
        }
        Ok(statemnts)
    }

    fn parse_var_decl(&self) -> Result<VarDecl, ParserError> {
        todo!()
    }
}
