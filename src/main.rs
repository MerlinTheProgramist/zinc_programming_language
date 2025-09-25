#![feature(peekable_next_if_map)]

mod cli;
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
};

use clap::Parser;
use cli::Args;
pub mod lexer;
use lexer::lex;
pub mod node;
pub mod parser;
pub mod token;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let mut input_file = fs::File::open(args.input_file)?;
    let mut input = String::new();
    input_file.read_to_string(&mut input)?;

    let tokens = lex(input.chars());

    if let Some(lexer_output) = args.lexer_output {
        if lexer_output == "-" {
            println!("{:?}", tokens);
        } else {
            let mut lexer_file = fs::File::open(lexer_output)?;
            lexer_file.write_fmt(format_args!("{:?}", tokens))?;
        }
    }

    let root = parser::Parser::new(tokens).parse();
    Ok(())
}
