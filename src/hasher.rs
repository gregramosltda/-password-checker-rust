use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use bcrypt::{hash, verify, DEFAULT_COST};
use colored::*;

#[derive(Debug, Clone, Copy)]
pub enum HashType {
    Argon2,
    Bcrypt,
}

pub struct Hasher;

impl Hasher {
    /// Gera hash Argon2id
    pub fn hash_argon2(password: &str) -> Result<String, String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        
        match argon2.hash_password(password.as_bytes(), &salt) {
            Ok(hash) => Ok(hash.to_string()),
            Err(e) => Err(format!("❌ Erro ao gerar hash Argon2: {}", e)),
        }
    }
    
    /// Gera hash Bcrypt
    pub fn hash_bcrypt(password: &str) -> Result<String, String> {
        match hash(password, DEFAULT_COST) {
            Ok(hash) => Ok(hash),
            Err(e) => Err(format!("❌ Erro ao gerar hash Bcrypt: {}", e)),
        }
    }
    
    /// Verifica senha contra hash Argon2
    pub fn verify_argon2(password: &str, hash_str: &str) -> Result<bool, String> {
        let parsed_hash = match PasswordHash::new(hash_str) {
            Ok(h) => h,
            Err(e) => return Err(format!("❌ Hash inválido: {}", e)),
        };
        
        match Argon2::default().verify_password(password.as_bytes(), &parsed_hash) {
            Ok(()) => Ok(true),
            Err(_) => Ok(false),
        }
    }
    
    /// Verifica senha contra hash Bcrypt
    pub fn verify_bcrypt(password: &str, hash_str: &str) -> Result<bool, String> {
        match verify(password, hash_str) {
            Ok(result) => Ok(result),
            Err(e) => Err(format!("❌ Erro ao verificar hash: {}", e)),
        }
    }
    
    /// Gera hash baseado no tipo
    pub fn hash_password(password: &str, hash_type: HashType) -> Result<String, String> {
        match hash_type {
            HashType::Argon2 => Self::hash_argon2(password),
            HashType::Bcrypt => Self::hash_bcrypt(password),
        }
    }
    
    /// Exibe hash formatado
    pub fn display_hash(hash: &str, hash_type: HashType) {
        let type_name = match hash_type {
            HashType::Argon2 => "Argon2id",
            HashType::Bcrypt => "Bcrypt",
        };
        
        println!("\n{}", "─".repeat(60));
        println!("{}", format!("🔐 HASH GERADO ({})", type_name).bold().green());
        println!("{}", "─".repeat(60));
        println!("{}\n", hash.cyan());
        println!("{}", "💡 Salve este hash para verificar a senha depois".dimmed());
        println!("{}", "   Use: --verify <hash>".dimmed());
        println!("{}", "─".repeat(60));
    }
}