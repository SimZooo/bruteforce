use std::{fs::File, io::{self, BufRead, BufReader}, path::{Path, PathBuf}, sync::Arc};
use clap::{ArgGroup, Parser, value_parser};
use bruteforce::{AttackType, send_reqs};
use reqwest::{Client, Method};
use colored::Colorize;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(group(ArgGroup::new("users_login").required(true)))]
#[command(group(ArgGroup::new("passwords_login").required(true)))]
pub struct Args {
    #[arg(value_parser = value_parser!(AttackType))]
    attack_type: AttackType,
    url: String,
    #[arg(short = 'U', group = "users_login")]
    users: Option<String>,
    #[arg(short = 'u', group = "users_login")]
    user: Option<String>,
    #[arg(short = 'P', group = "passwords_login")]
    passwords: Option<String>,
    #[arg(short = 'p', group = "passwords_login")]
    password: Option<String>,
}

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let read_lines = |path: &PathBuf| -> io::Result<Vec<String>> {
        let file = File::open(path).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        let reader = BufReader::new(file);
        Ok(reader.lines().filter_map(Result::ok).collect())
    };

    let args = Args::parse();

    // Meanwhile your client runs on the Tokio runtime
    let client = Client::new();

    let users;
    if let Some(users_path) = args.users {
        let users_path = PathBuf::from(Path::new(&users_path));

        users = match read_lines(&users_path) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Failed to read users file: {e}");
                Vec::new()
            }
        };
    } else {
        users = vec![args.user.unwrap()];
    }

    let passwords;
    if let Some(passwords_path) = args.passwords {
        let passwords_path = PathBuf::from(Path::new(&passwords_path));

        passwords = match read_lines(&passwords_path) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Failed to read users file: {e}");
                Vec::new()
            }
        };
    } else {
        passwords = vec![args.password.unwrap()];
    }

    let responses = send_reqs(Arc::new(client), args.url.clone(), Method::GET, users, passwords, args.attack_type).await;
    
    let mut lines = vec![];
    for (i, (user, pass)) in responses.iter().enumerate() {
        let line = format!("[{}]    url: {}    user: {}    pass: {}",  i.to_string().green(), args.url.green(), user.green(), pass.green());
        lines.push(line);
    }

    lines.iter().for_each(|line| println!("{}", line));
}