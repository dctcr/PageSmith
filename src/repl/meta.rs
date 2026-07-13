use crate::execution::engine::Engine;
use crate::Result;

pub fn handle_meta_command(input: &str, engine: &mut Engine) -> Result<bool> {
    match input {
        ".exit" | ".quit" => Ok(true),

        ".help" => {
            print_help();
            Ok(false)
        }

        ".tables" => {
            for table in engine.list_tables() {
                println!("{}", table.name);
            }
            Ok(false)
        }

        ".schema" => {
            for table in engine.list_tables() {
                println!("{}", table.to_create_statement());
            }
            Ok(false)
        }

        _ => {
            eprintln!("unknown command: {}", input);
            Ok(false)
        }
    }
}

fn print_help() {
    println!("PageSmith commands:");
    println!("   .help      Show this help message");
    println!("   .tables    List tables");
    println!("   .schema    Show table schemas");
    println!("   .exit      Exit PageSmith");
    println!("   .quit      Exit PageSmith");
}
