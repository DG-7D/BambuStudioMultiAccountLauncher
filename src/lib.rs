use std::{error, io::Write};

const BAMBU_CONFIG_DIR: &str = "%USERPROFILE%\\AppData\\Roaming\\BambuStudio";
const BAMBU_CONFIG_FILE: &str = "BambuNetworkEngine.conf";
const SEPARATOR_CONF_PROFILE: &str = "_";
const BAMBU_EXE_DIR: &str = "C:\\Program Files\\Bambu Studio";
const BAMBU_EXE_FILE: &str = "bambu-studio.exe";

pub fn run(config: &Config) -> Result<!, Box<dyn error::Error>> {
    let mut config_profile = config.profile.clone();
    let config_others = config.others.clone();

    'main_loop: loop {
        if config_profile.is_none() {
            let profile_list = get_profile_list()?;
            println!("\nSelect a profile or one of other options:");
            println!("Enter: Current ({})", get_current_profile()?);
            print_profile_list(&profile_list);
            println!("n: Create a new profile");
            println!("d: Delete a profile");
            println!("q: Exit");
            'key_loop: loop {
                match getch() {
                    '\r' => {
                        config_profile = Some(get_current_profile()?);
                        break 'key_loop;
                    }
                    char @ '1'..='9' => {
                        let index = char.to_digit(10).unwrap() - 1;
                        match profile_list.get(index as usize) {
                            Some(profile) => {
                                config_profile = Some(profile.to_string());
                                break 'key_loop;
                            }
                            None => {
                                continue 'key_loop;
                            }
                        }
                    }
                    'n' => {
                        print!("Enter a new profile name (empty: cancel): ");
                        std::io::stdout().flush().unwrap();
                        let mut profile_name = String::new();
                        std::io::stdin().read_line(&mut profile_name)?;
                        match profile_name.trim() {
                            "" => {
                                println!("Canceled.");
                            }
                            profile_name => {
                                if let Err(error) = create_profile(profile_name.trim().to_string())
                                {
                                    println!("Failed: {error}");
                                };
                            }
                        }
                        continue 'main_loop;
                    }
                    'd' => {
                        print!("Enter the profile name to delete (empty: cancel): ");
                        std::io::stdout().flush().unwrap();
                        let mut profile_name = String::new();
                        std::io::stdin().read_line(&mut profile_name)?;
                        match profile_name.trim() {
                            "" => {
                                println!("Canceled.")
                            }
                            profile_name => {
                                if let Err(error) = delete_profile(profile_name.to_string()) {
                                    println!("Failed: {error}");
                                };
                            }
                        }
                        continue 'main_loop;
                    }

                    'q' => {
                        std::process::exit(0);
                    }
                    '\x1a' => {
                        return Err(Box::new(std::io::Error::new(
                            std::io::ErrorKind::UnexpectedEof,
                            "EOF received. Exiting.",
                        )));
                    }
                    _ => {}
                };
            }
        } else if !get_profile_list()?.contains(&config_profile.clone().unwrap()) {
            // TODO: もっとちゃんとしたところで保証する
            println!("Profile `{}` not found.", config_profile.unwrap());
            config_profile = None;
            continue 'main_loop;
        }
        break 'main_loop;
    }
    set_profile(config_profile.unwrap())?;
    start_bambu(config_others)?;
    std::process::exit(0);
}

fn bambu_config_dir() -> std::path::PathBuf {
    return std::path::PathBuf::from(
        &BAMBU_CONFIG_DIR.replace("%USERPROFILE%", &std::env::var("USERPROFILE").unwrap()),
    );
}

fn create_profile(profile_name: String) -> Result<(), std::io::Error> {
    assert!(!profile_name.is_empty());
    let config_dir = bambu_config_dir();
    let file_name = format!("{BAMBU_CONFIG_FILE}{SEPARATOR_CONF_PROFILE}{profile_name}");
    let config_file = config_dir.join(file_name);
    if config_file.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            format!("Profile `{profile_name}` already exists."),
        ));
    }

    if get_current_profile()?.is_empty() && bambu_config_dir().join(BAMBU_CONFIG_FILE).exists() {
        std::fs::rename(config_dir.join(BAMBU_CONFIG_FILE), config_file)?;
        println!("Current profile moved as profile `{profile_name}`.");
        set_profile(profile_name.clone())?;
    } else {
        std::fs::File::create(config_file)?;
        println!("Profile `{profile_name}` created.");
    }

    return Ok(());
}

fn delete_profile(profile_name: String) -> Result<(), std::io::Error> {
    assert!(!profile_name.is_empty());
    let config_dir = bambu_config_dir();
    let file_name = format!("{BAMBU_CONFIG_FILE}{SEPARATOR_CONF_PROFILE}{profile_name}");
    let config_file = config_dir.join(file_name);
    std::fs::remove_file(config_file).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            std::io::Error::new(error.kind(), format!("Profile `{profile_name}` not found."))
        } else {
            error
        }
    })?;
    println!("Profile `{profile_name}` deleted.");
    return Ok(());
}

fn getch() -> char {
    use windows::Win32::System::Console::{
        GetStdHandle, INPUT_RECORD, KEY_EVENT, ReadConsoleInputW, STD_INPUT_HANDLE,
    };
    unsafe {
        let handle = GetStdHandle(STD_INPUT_HANDLE).unwrap();
        let mut input_record = [INPUT_RECORD::default()];
        let mut events_read: u32 = 0;
        loop {
            ReadConsoleInputW(handle, &mut input_record, &mut events_read).unwrap();
            if events_read > 0 && input_record[0].EventType == KEY_EVENT as u16 {
                let key_event = input_record[0].Event.KeyEvent;
                if !key_event.bKeyDown.as_bool() {
                    continue;
                }
                let unicode_char = key_event.uChar.UnicodeChar;
                if unicode_char != 0 {
                    return char::from_u32(unicode_char as u32).unwrap();
                }
            }
        }
    }
}

fn get_profile_list() -> Result<Vec<String>, std::io::Error> {
    let mut profile_list = Vec::<String>::new();
    let config_dir = bambu_config_dir();
    for entry in std::fs::read_dir(config_dir)? {
        let entry = entry?;
        let file_name_osstr = entry.file_name();
        let file_name = file_name_osstr.to_str().unwrap();
        if entry.file_type()?.is_file()
            && let Some(profile_name) =
                file_name.strip_prefix(&format!("{BAMBU_CONFIG_FILE}{SEPARATOR_CONF_PROFILE}"))
        {
            profile_list.push(profile_name.to_string());
        };
    }
    return Ok(profile_list);
}

fn get_current_profile() -> Result<String, std::io::Error> {
    use windows::Win32::Storage::FileSystem::{FindClose, FindFirstFileNameW, FindNextFileNameW};
    use windows::core::{HSTRING, PWSTR};
    let config_dir = bambu_config_dir();
    let config_file = config_dir.join(BAMBU_CONFIG_FILE);
    if !config_file.exists() {
        return Ok(String::from(""));
    }
    let filename = HSTRING::from(config_file.as_path());
    let mut linkname = [0u16; 1024];
    let mut stringlength: u32 = linkname.len() as u32;
    let handle = unsafe {
        FindFirstFileNameW(
            &filename,
            0,
            &mut stringlength,
            PWSTR::from_raw(linkname.as_mut_ptr()),
        )
    }
    .unwrap();
    loop {
        let link_path = std::path::PathBuf::from(
            unsafe { PWSTR::from_raw(linkname.as_mut_ptr()).to_string() }.unwrap(),
        );
        if link_path.parent().unwrap()
            == config_dir
                .components()
                .filter(|c| !matches!(c, std::path::Component::Prefix(_)))
                .collect::<std::path::PathBuf>()
        {
            let file_name = link_path.file_name().unwrap().to_str().unwrap();
            if let Some(profile_name) =
                file_name.strip_prefix(&format!("{BAMBU_CONFIG_FILE}{SEPARATOR_CONF_PROFILE}"))
            {
                unsafe { FindClose(handle).unwrap() };
                return Ok(profile_name.to_string());
            }
        }
        stringlength = linkname.len() as u32;
        if let Err(_) = unsafe {
            FindNextFileNameW(
                handle,
                &mut stringlength,
                PWSTR::from_raw(linkname.as_mut_ptr()),
            )
        } {
            unsafe { FindClose(handle).unwrap() };
            return Ok(String::from(""));
        };
    }
}

fn is_bambu_running() -> bool {
    return std::process::Command::new("tasklist")
        .args(["/fi", &format!("imagename eq {BAMBU_EXE_FILE}"), "/nh"])
        .output()
        .unwrap()
        .stdout
        .windows(BAMBU_EXE_FILE.len())
        .any(|window| window == BAMBU_EXE_FILE.as_bytes()); // stdoutの文字コードは環境依存
}

fn kill_bambu() {
    const TIMEOUT: u32 = 5;

    if !is_bambu_running() {
        return;
    }
    println!("Closing Bambu Studio.");
    std::process::Command::new("taskkill")
        .args(["/im", BAMBU_EXE_FILE])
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
            'm' => {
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
            'k' => {
                println!("Killing Bambu Studio forcefully.");
                std::process::Command::new("taskkill")
                    .args(["/f", "/im", BAMBU_EXE_FILE])
                    .stdout(std::process::Stdio::null())
                    .spawn()
                    .unwrap();
                while is_bambu_running() {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
                return;
            }
            'q' => {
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

    let config_dir = bambu_config_dir();
    let config_file = config_dir.join(BAMBU_CONFIG_FILE);
    if current_profile_name == "" {
        if config_file.exists() {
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
                    'k' => {
                        return Ok(());
                    }
                    'o' => {
                        break;
                    }
                    'q' => {
                        println!("Cancelled.");
                        std::process::exit(0);
                    }
                    _ => {}
                }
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

        loop {
            match getch() {
                'c' => {
                    kill_bambu();
                    break;
                }
                'k' => {
                    return Ok(());
                }
                'q' => {
                    println!("Cancelled.");
                    std::process::exit(0);
                }
                _ => {}
            }
        }
    }

    if config_file.exists() {
        std::fs::remove_file(config_file)?;
    }
    let file_name = format!("{BAMBU_CONFIG_FILE}{SEPARATOR_CONF_PROFILE}{profile_name}");
    std::fs::hard_link(
        config_dir.join(file_name),
        config_dir.join(BAMBU_CONFIG_FILE),
    )?;
    println!("Profile `{profile_name}` set.");
    return Ok(());
}

fn start_bambu(args: Vec<String>) -> Result<(), std::io::Error> {
    println!("Starting Bambu Studio.");
    let exe_dir = std::path::PathBuf::from(BAMBU_EXE_DIR);
    std::process::Command::new(exe_dir.join(BAMBU_EXE_FILE))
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
