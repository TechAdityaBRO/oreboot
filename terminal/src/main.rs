use std::io::{self, Write};

fn execute(line: &str) -> bool {
    let mut parts = line.trim().splitn(2, char::is_whitespace);
    let command = parts.next().unwrap_or("");
    let argument = parts.next().unwrap_or("").trim();

    match command {
        "help" => println!("Commands: help, version, echo <text>, exit"),
        "version" => println!("Oreboot terminal prototype 0.1.0"),
        "echo" => println!("{argument}"),
        "exit" | "quit" => return false,
        "" => {}
        _ => println!("Unknown command. Type 'help'."),
    }
    true
}

fn main() {
    println!("Oreboot terminal prototype — host-side only");
    let stdin = io::stdin();
    loop {
        print!("oreboot> ");
        if io::stdout().flush().is_err() {
            break;
        }
        let mut line = String::new();
        match stdin.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) if !execute(&line) => break,
            Ok(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::execute;

    #[test]
    fn unknown_command_does_not_execute_host_processes() {
        assert!(execute("not-a-command"));
    }
}
