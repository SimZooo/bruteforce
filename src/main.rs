use std::path::{Path, PathBuf};

use bruteforce::{AttackType, BruteType, send_reqs};
use reqwest::{Client, Method};
mod server;

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let server_thread = std::thread::spawn(|| {
        actix_web::rt::System::new().block_on(async {
            server::start().await.unwrap();
        });
    });

    // Meanwhile your client runs on the Tokio runtime
    let url = "http://localhost:8080/";
    let client = Client::new();

    let path = PathBuf::from(Path::new("PATH_TO_WORDLIST"));
    
    let body = "username=^USER^&password=^PASS^".to_string();
    let responses = send_reqs(client.clone(), url.to_string(), body, Method::POST, vec![path.clone(), path.clone()], BruteType::Snipe, AttackType::Form).await;
    println!("{responses:?}");

    server_thread.join().unwrap();
}