use std::path::PathBuf;

use clap::Parser;
use pagesmith::repl::shell::Shell;
use pagesmith::{Engine, Result};

#[derive(Parser, Debug)]
#[command(name = "pagesmith")]
#[command(version)]
#[command(about = "A local educational relational database in Rust")]
struct Cli {
    #[arg(default_value = "./pagesmith.db")]
    database: PathBuf,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {}", err);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    let engine = Engine::open(&cli.database)?;
    let mut shell = Shell::new(engine, cli.database);

    shell.run()
}
