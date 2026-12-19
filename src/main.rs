use std::env;
use std::io::IsTerminal;
use std::process;

use bambu_launcher::Config;

fn main() {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() || !std::io::stderr().is_terminal() {
        if env::var("BAMBU_LAUNCHER_RELAUNCHED").is_ok() {
            process::exit(1);
        }

        let stdin = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("CONIN$")
            .unwrap();
        let stdout = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("CONOUT$")
            .unwrap();
        let stderr = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("CONOUT$")
            .unwrap();
        std::process::Command::new(std::env::current_exe().unwrap())
            .env("BAMBU_LAUNCHER_RELAUNCHED", "1")
            .args(env::args().skip(1))
            .stdin(stdin)
            .stdout(stdout)
            .stderr(stderr)
            .spawn()
            .unwrap();
        process::exit(0);
    }

    println!("Bambu Studio Multi-Account Launcher v{}", env!("CARGO_PKG_VERSION"));
    let config = Config::new(env::args()).unwrap_or_else(|err| {
        eprintln!("ERROR: Invalid syntax. {}", err);
        process::exit(1);
    });
    loop {
        match bambu_launcher::run(&config) {
            Ok(true) => {
                continue;      
            }
            Ok(false) => {
                process::exit(0);
            }
            Err(e) => {
                eprintln!("ERROR: {}", e);
                process::exit(1);
            }
        }
    }
}

