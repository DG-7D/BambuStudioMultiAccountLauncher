use getch_rs::Key;
use std::{error, io::Write};

const BAMBU_CONFIG_FILE: &str = "BambuNetworkEngine.conf";
const SEPARATOR_CONF_PROFILE: &str = "_";

#[cfg(target_os = "windows")]
const BAMBU_EXE_FILE: &str = "bambu-studio.exe";
#[cfg(target_os = "macos")]
const BAMBU_EXE_FILE: &str = "BambuStudio";

pub fn run(config: &Config) -> Result<bool, Box<dyn error::Error>> {
    let mut config_profile = config.profile.clone();
    let config_others = config.others.clone();

    if config_profile.is_none() {
        let profile_list = get_profile_list()?;
        println!("\nSelect a profile or one of other options:");
        println!("Enter: Current ({})", get_current_profile()?);
        print_profile_list(&profile_list);
        println!("n: Create a new profile");
        println!("d: Delete a profile");
        println!("q: Exit");
        loop {
            match getch() {
                Key::Char('\r') => {
                    config_profile = Some(get_current_profile()?);
                    break;
                }
                Key::Char(char @ '1'..'9') => {
                    let index = char.to_digit(10).unwrap() - 1;
                    if index >= profile_list.len() as u32 {
                        continue;
                    }
                    config_profile = Some(profile_list.get(index as usize).unwrap().to_string());
                    break;
                }
                Key::Char('n') => {
                    print!("Enter a new profile name: ");
                    std::io::stdout().flush().unwrap();
                    let mut profile_name = String::new();
                    std::io::stdin().read_line(&mut profile_name)?;
                    match create_profile(profile_name.trim().to_string()) {
                        Ok(_) => {}
                        Err(error) => {
                            println!("Failed: {}", error);
                        }
                    };
                    return Ok(true);
                }
                Key::Char('d') => {
                    print!("Enter the profile name to delete: ");
                    std::io::stdout().flush().unwrap();
                    let mut profile_name = String::new();
                    std::io::stdin().read_line(&mut profile_name)?;
                    match delete_profile(profile_name.trim().to_string()) {
                        Ok(_) => {}
                        Err(error) => {
                            println!("Failed: {}", error);
                        }
                    };
                    return Ok(true);
                }

                Key::Char('q') => {
                    return Ok(false);
                }
                _ => {}
            };
        }
    }
    set_profile(config_profile.unwrap())?;
    start_bambu(config_others)?;
    return Ok(false);
}

#[cfg(target_os = "windows")]
fn bambu_config_dir() -> std::path::PathBuf {
    return std::path::PathBuf::from(format!(
        "{}\\AppData\\Roaming\\BambuStudio",
        std::env::var("USERPROFILE").unwrap()
    ));
}
#[cfg(target_os = "macos")]
fn bambu_config_dir() -> std::path::PathBuf {
    return std::path::PathBuf::from(format!(
        "{}/Library/Application Support/BambuStudio",
        std::env::var("HOME").unwrap()
    ));
}

fn create_profile(profile_name: String) -> Result<(), std::io::Error> {
    if profile_name.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Profile name cannot be empty.",
        ));
    }
    let config_dir = bambu_config_dir();
    let file_name = format!(
        "{}{}{}",
        BAMBU_CONFIG_FILE, SEPARATOR_CONF_PROFILE, profile_name
    );
    let config_file = config_dir.join(file_name);
    if config_file.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            format!("Profile `{}` already exists.", profile_name),
        ));
    }

    if get_current_profile()?.is_empty() {
        #[cfg(target_os = "windows")]
        std::fs::hard_link(config_dir.join(BAMBU_CONFIG_FILE), config_file)?;
        #[cfg(target_os = "macos")]
        {
            std::fs::rename(config_dir.join(BAMBU_CONFIG_FILE), &config_file)?;
            std::os::unix::fs::symlink(config_file, config_dir.join(BAMBU_CONFIG_FILE))?;
        }
        println!("Current profile copied as profile `{}`.", profile_name);
    } else {
        std::fs::File::create(config_file)?;
        println!("Profile `{}` created.", profile_name);
    }

    return Ok(());
}

fn delete_profile(profile_name: String) -> Result<(), std::io::Error> {
    if profile_name.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Profile name cannot be empty.",
        ));
    }
    let config_dir = bambu_config_dir();
    let file_name = format!(
        "{}{}{}",
        BAMBU_CONFIG_FILE, SEPARATOR_CONF_PROFILE, profile_name
    );
    let config_file = config_dir.join(file_name);
    if !config_file.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("Profile `{}` not found.", profile_name),
        ));
    }
    std::fs::remove_file(config_file)?;
    println!("Profile `{}` deleted.", profile_name);
    return Ok(());
}

fn getch() -> getch_rs::Key {
    use getch_rs::Getch;
    let g = Getch::new();
    return g.getch().unwrap();
}

fn get_profile_list() -> Result<Vec<String>, std::io::Error> {
    let mut profile_list = Vec::<String>::new();
    let config_dir = bambu_config_dir();
    for entry in std::fs::read_dir(config_dir)? {
        let entry = entry?;
        let file_name_osstr = entry.file_name();
        let file_name = file_name_osstr.to_str().unwrap();
        if entry.file_type()?.is_file()
            && file_name.starts_with(&format!("{}{}", BAMBU_CONFIG_FILE, SEPARATOR_CONF_PROFILE))
        {
            profile_list.push(
                file_name[BAMBU_CONFIG_FILE.len() + SEPARATOR_CONF_PROFILE.len()..].to_string(),
            );
        };
    }
    return Ok(profile_list);
}

// #[cfg(target_os = "windows")]
fn get_current_profile() -> Result<String, std::io::Error> {
    let config_dir = bambu_config_dir();
    let config_file = config_dir.join(BAMBU_CONFIG_FILE);
    let current_config = match std::fs::read(&config_file) {
        Ok(config) => config,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!(
                "`{}` not found. Creating empty one.",
                &config_file.to_str().unwrap()
            );
            std::fs::File::create(&config_file)?;
            return Ok(String::from(""));
        }
        Err(error) => return Err(error),
    };
    for profile in get_profile_list()? {
        let file_name = format!("{}{}{}", BAMBU_CONFIG_FILE, SEPARATOR_CONF_PROFILE, profile);
        let checking_config = std::fs::read(config_dir.join(file_name))?;
        if checking_config == current_config {
            return Ok(profile);
        }
    }
    return Ok(String::from(""));
}
// #[cfg(target_os = "macos")]
// fn get_current_profile() -> Result<String, std::io::Error> {
//     let config_dir = bambu_config_dir();
//     let config_file = config_dir.join(BAMBU_CONFIG_FILE);
//     if !config_file.exists() {
//         println!(
//             "`{}` not found. Creating empty one.",
//             &config_file.to_str().unwrap()
//         );
//         std::fs::File::create(&config_file)?;
//         return Ok(String::from(""));
//     }
//     if !config_file.is_symlink() {
//         return Ok(String::from(""));
//     }
//     let target_name = config_file.read_link()?.file_name().unwrap().to_str().unwrap();
//     if !target_name.starts_with(&format!("{}{}", BAMBU_CONFIG_FILE, SEPARATOR_CONF_PROFILE)) {
//         println!("`{}` is linked with `{}`. Making it a regular file.", BAMBU_CONFIG_FILE, target_name);
//         std::fs::remove_file(config_file)?;
//         std::fs::copy(target_name, config_file)?;
//         return Ok(String::from(""));
//     }
//     return Ok(String::from(""));
// }

#[cfg(target_os = "windows")]
fn is_bambu_running() -> bool {
    let stdout = std::process::Command::new("tasklist")
        .args(["/fi", &format!("imagename eq {}", BAMBU_EXE_FILE)])
        .output()
        .unwrap()
        .stdout;
    let stdout = String::from_utf8(stdout).unwrap();
    return stdout.contains(BAMBU_EXE_FILE);
}
#[cfg(target_os = "macos")]
fn is_bambu_running() -> bool {
    std::process::Command::new("pgrep")
        .args(["-x", BAMBU_EXE_FILE])
        .output()
        .unwrap()
        .status
        .code()
        .unwrap()
        == 0
}

fn kill_bambu() {
    use getch_rs::Key;
    const TIMEOUT: u32 = 5;

    if !is_bambu_running() {
        return;
    }
    println!("Closing Bambu Studio.");
    #[cfg(target_os = "windows")]
    std::process::Command::new("taskkill")
        .args(["/im", BAMBU_EXE_FILE])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    #[cfg(target_os = "macos")]
    std::process::Command::new("osascript")
        .args(["-e", "tell application \"BambuStudio\" to quit"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..TIMEOUT {
        std::thread::sleep(std::time::Duration::from_secs(1));
        if !is_bambu_running() {
            return;
        }
    }
    println!("");
    println!(
        "Bambu Studio was not closed within {} seconds. Bambu Studio may be asking for confirmation.",
        TIMEOUT
    );
    println!("Please choose one of the following options:");
    println!("m: Close mannually");
    println!("k: Kill forcefully");
    println!("q: Cancel and exit");

    loop {
        match getch() {
            Key::Char('m') => {
                print!("Wait for Bambu Studio mannually closed .");
                std::io::stdout().flush().unwrap();
                while is_bambu_running() {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    print!(" .");
                    std::io::stdout().flush().unwrap();
                }
                println!();
                return;
            }
            Key::Char('k') => {
                println!("Killing Bambu Studio forcefully.");
                #[cfg(target_os = "windows")]
                std::process::Command::new("taskkill")
                    .args(["/f", "/im", BAMBU_EXE_FILE])
                    .stdout(std::process::Stdio::null())
                    .spawn()
                    .unwrap();
                #[cfg(target_os = "macos")]
                std::process::Command::new("pkill")
                    .args(["-x", BAMBU_EXE_FILE])
                    .stdout(std::process::Stdio::null())
                    .spawn()
                    .unwrap();
                while is_bambu_running() {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
                return;
            }
            Key::Char('q') => {
                println!("Cancelled.");
                std::process::exit(0);
            }
            _ => {}
        }
    }
}

fn print_profile_list(profile_list: &Vec<String>) {
    for (i, profile) in profile_list.iter().enumerate() {
        println!("{}: {}", i + 1, profile);
    }
    return;
}

fn set_profile(profile_name: String) -> Result<(), std::io::Error> {
    let current_profile_name = get_current_profile()?;
    if profile_name == current_profile_name {
        println!("The selected profile `{}` is already set.", profile_name);
        return Ok(());
    }

    if current_profile_name == "" {
        println!("\n`{}` is not linked with any profile.", BAMBU_CONFIG_FILE);
        println!("Select one of the following options:");
        println!("k: Keep current `{}`.", BAMBU_CONFIG_FILE);
        println!(
            "o: Overwrite current `{}` with selected profile.",
            BAMBU_CONFIG_FILE
        );
        println!("q: Cancel and exit.");
        loop {
            match getch() {
                Key::Char('k') => {
                    return Ok(());
                }
                Key::Char('o') => {
                    break;
                }
                Key::Char('q') => {
                    println!("Cancelled.");
                    std::process::exit(0);
                }
                _ => {}
            }
        }
    }

    if is_bambu_running() {
        println!(
            "\nBambu Studio is already running with different profile. Select one of the following options:"
        );
        println!(
            "c: Close existing instance and restart with selected profile ({}).",
            profile_name
        );
        println!("k: Keep current profile ({}).", current_profile_name);
        println!("q: Cancel and exit.");

        use getch_rs::Key;
        loop {
            match getch() {
                Key::Char('c') => {
                    kill_bambu();
                    break;
                }
                Key::Char('k') => {
                    return Ok(());
                }
                Key::Char('q') => {
                    println!("Cancelled.");
                    std::process::exit(0);
                }
                _ => {}
            }
        }
    }

    let config_dir = bambu_config_dir();
    std::fs::remove_file(config_dir.join(BAMBU_CONFIG_FILE))?;
    let file_name = format!(
        "{}{}{}",
        BAMBU_CONFIG_FILE, SEPARATOR_CONF_PROFILE, profile_name
    );
    #[cfg(target_os = "windows")]
    std::fs::hard_link(
        config_dir.join(file_name),
        config_dir.join(BAMBU_CONFIG_FILE),
    )?;
    #[cfg(target_os = "macos")]
    std::os::unix::fs::symlink(
        config_dir.join(file_name),
        config_dir.join(BAMBU_CONFIG_FILE),
    )?;
    println!("Profile `{}` set.", profile_name);
    return Ok(());
}

#[cfg(target_os = "windows")]
fn start_bambu(args: Vec<String>) -> Result<(), std::io::Error> {
    println!("Starting Bambu Studio.");
    let exe_dir = std::path::PathBuf::from("C:\\Program Files\\Bambu Studio");
    std::process::Command::new(exe_dir.join(BAMBU_EXE_FILE))
        .args(args)
        .spawn()
        .unwrap();
    return Ok(());
}
#[cfg(target_os = "macos")]
fn start_bambu(args: Vec<String>) -> Result<(), std::io::Error> {
    println!("Starting Bambu Studio.");
    std::process::Command::new("open")
        .args(["/Applications/BambuStudio.app", "--args"])
        .args(args)
        .spawn()
        .unwrap();
    return Ok(());
}

pub struct Config {
    profile: Option<String>,
    others: Vec<String>,
}
impl Config {
    pub fn new(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let mut profile = None;
        let mut others = Vec::new();

        while let Some(arg) = args.next() {
            if arg == "--profile" {
                if profile.is_some() {
                    return Err("'--profile' option is not allowed more than '1' time(s).");
                }
                profile = match args.next() {
                    Some(val) => Some(val),
                    None => return Err("Value expected for '--profile'."),
                };
                continue;
            } else {
                others.push(arg);
            }
        }

        return Ok(Config { profile, others });
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn args_empty() {
        let args = vec![String::from("test.exe")].into_iter();
        let config = Config::new(args).unwrap();
        assert_eq!(config.profile, None);
        assert_eq!(config.others, Vec::<String>::new());
    }
    #[test]
    fn args_only_profile() {
        let args = vec![
            String::from("test.exe"),
            String::from("--profile"),
            String::from("profile"),
        ]
        .into_iter();
        let config = Config::new(args).unwrap();
        assert_eq!(config.profile, Some(String::from("profile")));
        assert_eq!(config.others, Vec::<String>::new());
    }
    #[test]
    fn args_only_others() {
        let args = vec![String::from("test.exe"), String::from("filename.3mf")].into_iter();
        let config = Config::new(args).unwrap();
        assert_eq!(config.profile, None);
        assert_eq!(config.others, vec![String::from("filename.3mf")]);
    }
    #[test]
    fn args_profile_others() {
        let args = vec![
            String::from("test.exe"),
            String::from("--profile"),
            String::from("profile"),
            String::from("filename.3mf"),
        ]
        .into_iter();
        let config = Config::new(args).unwrap();
        assert_eq!(config.profile, Some(String::from("profile")));
        assert_eq!(config.others, vec![String::from("filename.3mf")]);
    }
    #[test]
    fn args_othrers_profile() {
        let args = vec![
            String::from("test.exe"),
            String::from("filename.3mf"),
            String::from("--profile"),
            String::from("profile"),
        ]
        .into_iter();
        let config = Config::new(args).unwrap();
        assert_eq!(config.profile, Some(String::from("profile")));
        assert_eq!(config.others, vec![String::from("filename.3mf")]);
    }
    #[test]
    #[should_panic(expected = "Value expected for '--profile'.")]
    fn args_profile_without_value() {
        let args = vec![String::from("test.exe"), String::from("--profile")].into_iter();
        Config::new(args).unwrap();
    }
    #[test]
    #[should_panic(expected = "'--profile' option is not allowed more than '1' time(s).")]
    fn args_multiple_profile() {
        let args = vec![
            String::from("test.exe"),
            String::from("--profile"),
            String::from("profile1"),
            String::from("--profile"),
            String::from("profile2"),
        ]
        .into_iter();
        Config::new(args).unwrap();
    }
}
