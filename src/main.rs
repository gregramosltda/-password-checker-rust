mod checker;
mod hasher;
mod utils;

use clap::{Parser, Subcommand};
use colored::*;
use checker::PasswordStrength;
use hasher::{HashType, Hasher};
use utils::print_banner;

#[derive(Parser)]
#[command(name = "pwd-checker")]
#[command(about = "Password strength checker & hasher CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Check password strength
    Check,
    /// Hash a password
    Hash {
        #[arg(short, long, value_enum)]
        algorithm: Option<HashAlgorithm>,
    },
    /// Verify password against hash
    Verify {
        #[arg(short, long)]
        hash: String,
        #[arg(short, long)]
        algorithm: HashAlgorithm,
    },
}

#[derive(clap::ValueEnum, Clone, Copy, Debug)]
enum HashAlgorithm {
    Argon2,
    Bcrypt,
}

impl From<HashAlgorithm> for HashType {
    fn from(alg: HashAlgorithm) -> Self {
        match alg {
            HashAlgorithm::Argon2 => HashType::Argon2,
            HashAlgorithm::Bcrypt => HashType::Bcrypt,
        }
    }
}

fn main() {
    let cli = Cli::parse();
    print_banner();
    
    match &cli.command {
        Some(Commands::Check) => {
            println!("{}", "📝 Digite a senha para análise (não será exibida)".yellow());
            let password = utils::get_password();
            
            if password.is_empty() {
                println!("{}", "❌ Senha não pode estar vazia!".red());
                return;
            }
            
            let strength = PasswordStrength::new(&password);
            strength.display();
        }
        Some(Commands::Hash { algorithm }) => {
            let hash_type = if let Some(alg) = algorithm {
                HashType::from(*alg)
            } else {
                println!("{}", "📌 Usando Argon2id por padrão".dimmed());
                HashType::Argon2
            };
            
            let password = utils::get_password();
            if password.is_empty() {
                println!("{}", "❌ Senha não pode estar vazia!".red());
                return;
            }
            
            match Hasher::hash_password(&password, hash_type) {
                Ok(hash) => Hasher::display_hash(&hash, hash_type),
                Err(e) => println!("{}", e.red()),
            }
        }
        Some(Commands::Verify { hash, algorithm }) => {
            let hash_type = HashType::from(*algorithm);
            let password = utils::get_password();
            
            if password.is_empty() || hash.is_empty() {
                println!("{}", "❌ Senha e hash são obrigatórios!".red());
                return;
            }
            
            let result = match hash_type {
                HashType::Argon2 => Hasher::verify_argon2(&password, hash),
                HashType::Bcrypt => Hasher::verify_bcrypt(&password, hash),
            };
            
            match result {
                Ok(true) => println!("{}", "✅ Senha CORRESPONDE ao hash!".green().bold()),
                Ok(false) => println!("{}", "❌ Senha NÃO CORRESPONDE ao hash!".red().bold()),
                Err(e) => println!("{}", e.red()),
            }
        }
        None => {
            println!("{}", "Uso: pwd-checker <comando>".yellow());
            println!("  pwd-checker check     - Analisa força da senha");
            println!("  pwd-checker hash      - Gera hash da senha (Argon2/Bcrypt)");
            println!("  pwd-checker verify    - Verifica senha contra hash");
            println!("\n{}", "Exemplo:".dimmed());
            println!("  pwd-checker check");
            println!("  pwd-checker hash --algorithm bcrypt");
            println!("  pwd-checker verify --hash <hash> --algorithm argon2");
        }
    }
}