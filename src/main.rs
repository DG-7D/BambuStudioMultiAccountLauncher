use std::env;
use std::io::IsTerminal;
use std::process;

use bambu_launcher::Config;

fn main() {
    let is_relaunched = env::var("BAMBU_LAUNCHER_RELAUNCHED").is_ok();
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() || !std::io::stderr().is_terminal() {
        if is_relaunched {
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

    if is_relaunched {
        // use windows::Win32::Foundation::{SetHandleInformation, HANDLE_FLAG_INHERIT, HANDLE_FLAGS};
        // use windows::Win32::System::Console::{GetStdHandle, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE};

        const STD_INPUT_HANDLE: u32 = -10i32 as u32;
        const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
        const STD_ERROR_HANDLE: u32 = -12i32 as u32;
        const INVALID_HANDLE_VALUE: isize = -1;
        const HANDLE_FLAG_INHERIT: u32 = 0x00000001;

        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetStdHandle(nStdHandle: u32) -> isize;
            fn SetHandleInformation(hObject: isize, dwMask: u32, dwFlags: u32) -> i32;
        }

        unsafe {
            for std_handle in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
                let handle = GetStdHandle(std_handle);
                if handle != 0 && handle != INVALID_HANDLE_VALUE {
                    SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0);
                };
            }
        }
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

