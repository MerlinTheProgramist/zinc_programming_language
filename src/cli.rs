use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
pub struct Args {
    /// optional intermediate token represenation
    #[arg(short = 't')]
    pub lexer_output: Option<String>,
    /// binary output file
    #[arg(short = 'o', default_value = "o.out")]
    pub output_file: PathBuf,
    /// .zn input file
    #[arg(required = true)]
    pub input_file: PathBuf,
}
