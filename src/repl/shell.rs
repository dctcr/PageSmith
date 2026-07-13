use std::path::PathBuf;

use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;

use crate::execution::engine::Engine;
use crate::repl::meta::handle_meta_command;
use crate::repl::output::print_execution_result;
use crate::Result;

pub struct Shell {
    engine: Engine,
    database_path: PathBuf,
}

impl Shell {
    pub fn new(engine: Engine, database_path: PathBuf) -> Self {
        Self {
            engine,
            database_path,
        }
    }

    pub fn run(&mut self) -> Result<()> {
        println!("PageSmith v{}", env!("CARGO_PKG_VERSION"));
        println!("Opened database: {}", self.database_path.display());
        println!("Type .help for help.");

        let mut editor = DefaultEditor::new()
            .map_err(|err| crate::error::PageSmithError::Execution(err.to_string()))?;

        loop {
            match editor.readline("pagesmith> ") {
                Ok(line) => {
                    let input = line.trim();

                    if input.is_empty() {
                        continue;
                    }

                    let _ = editor.add_history_entry(input);

                    if input.starts_with(".") {
                        if handle_meta_command(input, &mut self.engine)? {
                            break;
                        }
                        continue;
                    }

                    match self.engine.execute(input) {
                        Ok(result) => print_execution_result(&result),
                        Err(err) => eprintln!("error: {}", err),
                    }
                }

                Err(ReadlineError::Interrupted) => {
                    println!("CTRL-C");
                    continue;
                }

                Err(ReadlineError::Eof) => {
                    println!();
                    break;
                }

                Err(err) => {
                    eprintln!("error: {}", err);
                    break;
                }
            }
        }

        Ok(())
    }
}
