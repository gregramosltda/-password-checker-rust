use std::io::{self, Write};
use colored::*;

/// Funções utilitárias para o password checker
pub fn print_banner() {
    println!("\n{}", "═".repeat(60));
    println!("  🔐 PASSWORD STRENGTH CHECKER & HASHER");
    println!("  Rust CLI Tool - Argon2/Bcrypt");
    println!("{}", "═".repeat(60));
    println!();
}

pub fn print_result(title: &str, content: &str, color: colored::Color) {
    println!("{}", title.bold().color(color));
    println!("  {}", content);
}

pub fn get_password() -> String {
    print!("🔑 Enter password: ");
    io::stdout().flush().unwrap();
    
    let mut password = String::new();
    io::stdin().read_line(&mut password).unwrap();
    password.trim().to_string()
}

pub fn get_password_confirm() -> (String, String) {
    let pwd1 = get_password();
    print!("🔑 Confirm password: ");
    io::stdout().flush().unwrap();
    let mut pwd2 = String::new();
    io::stdin().read_line(&mut pwd2).unwrap();
    (pwd1, pwd2.trim().to_string())
}