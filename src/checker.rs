use colored::*;

#[derive(Debug)]
pub struct PasswordStrength {
    pub score: u8,          // 0-100
    pub rating: String,     // Fraco, Médio, Forte, Excelente
    pub entropy: f64,       // Bits de entropia
    pub length: usize,
    pub has_uppercase: bool,
    pub has_lowercase: bool,
    pub has_digits: bool,
    pub has_special: bool,
    pub suggestions: Vec<String>,
}

impl PasswordStrength {
    pub fn new(password: &str) -> Self {
        let length = password.len();
        let has_uppercase = password.chars().any(|c| c.is_uppercase());
        let has_lowercase = password.chars().any(|c| c.is_lowercase());
        let has_digits = password.chars().any(|c| c.is_digit(10));
        let has_special = password.chars().any(|c| !c.is_alphanumeric());
        
        // Calcula entropia
        let charset_size = Self::calculate_charset_size(&password);
        let entropy = if length > 0 {
            (length as f64) * (charset_size as f64).log2()
        } else {
            0.0
        };
        
        // Calcula score (0-100)
        let score = Self::calculate_score(
            length,
            has_uppercase,
            has_lowercase,
            has_digits,
            has_special,
            entropy,
        );
        
        // Determina rating
        let rating = match score {
            0..=25 => "🔴 Fraco".red().to_string(),
            26..=50 => "🟡 Médio".yellow().to_string(),
            51..=75 => "🟢 Forte".green().to_string(),
            _ => "🌟 Excelente".bright_green().to_string(),
        };
        
        // Gera sugestões
        let suggestions = Self::generate_suggestions(
            length,
            has_uppercase,
            has_lowercase,
            has_digits,
            has_special,
        );
        
        Self {
            score,
            rating,
            entropy,
            length,
            has_uppercase,
            has_lowercase,
            has_digits,
            has_special,
            suggestions,
        }
    }
    
    fn calculate_charset_size(password: &str) -> u32 {
        let mut size = 0;
        if password.chars().any(|c| c.is_uppercase()) { size += 26; }
        if password.chars().any(|c| c.is_lowercase()) { size += 26; }
        if password.chars().any(|c| c.is_digit(10)) { size += 10; }
        if password.chars().any(|c| !c.is_alphanumeric()) { size += 33; }
        size.max(1)
    }
    
    fn calculate_score(
        length: usize,
        has_uppercase: bool,
        has_lowercase: bool,
        has_digits: bool,
        has_special: bool,
        entropy: f64,
    ) -> u8 {
        let mut score = 0;
        
        // Comprimento
        score += match length {
            0..=4 => 0,
            5..=8 => 10,
            9..=12 => 20,
            13..=16 => 30,
            _ => 40,
        };
        
        // Diversidade de caracteres
        let mut diversity = 0;
        if has_uppercase { diversity += 1; }
        if has_lowercase { diversity += 1; }
        if has_digits { diversity += 1; }
        if has_special { diversity += 1; }
        score += diversity * 10;
        
        // Entropia (máximo 20 pontos)
        let entropy_score = (entropy / 100.0 * 20.0).min(20.0);
        score += entropy_score as u8;
        
        score.min(100)
    }
    
    fn generate_suggestions(
        length: usize,
        has_uppercase: bool,
        has_lowercase: bool,
        has_digits: bool,
        has_special: bool,
    ) -> Vec<String> {
        let mut suggestions = Vec::new();
        
        if length < 8 {
            suggestions.push("Use pelo menos 8 caracteres".to_string());
        }
        if !has_uppercase {
            suggestions.push("Adicione letras maiúsculas".to_string());
        }
        if !has_lowercase {
            suggestions.push("Adicione letras minúsculas".to_string());
        }
        if !has_digits {
            suggestions.push("Adicione números".to_string());
        }
        if !has_special {
            suggestions.push("Adicione caracteres especiais (!@#$%)".to_string());
        }
        if length < 12 && (has_uppercase && has_lowercase && has_digits && has_special) {
            suggestions.push("Aumente o comprimento para 12+ caracteres para força máxima".to_string());
        }
        if suggestions.is_empty() {
            suggestions.push("✅ Excelente senha!".to_string());
        }
        
        suggestions
    }
    
    pub fn display(&self) {
        use colored::*;
        
        println!("\n{}", "─".repeat(50));
        println!("{}", "📊 ANÁLISE DA SENHA".bold().cyan());
        println!("{}", "─".repeat(50));
        
        println!("  {}: {}", "Comprimento".bold(), self.length);
        println!("  {}: {:.2} bits", "Entropia".bold(), self.entropy);
        println!("  {}: {}", "Pontuação".bold(), self.score);
        println!("  {}: {}", "Classificação".bold(), self.rating);
        
        println!("\n  {}:", "Características".bold());
        println!("    • {}: {}", "Maiúsculas".bold(), if self.has_uppercase { "✅" } else { "❌" });
        println!("    • {}: {}", "Minúsculas".bold(), if self.has_lowercase { "✅" } else { "❌" });
        println!("    • {}: {}", "Números".bold(), if self.has_digits { "✅" } else { "❌" });
        println!("    • {}: {}", "Especiais".bold(), if self.has_special { "✅" } else { "❌" });
        
        if !self.suggestions.is_empty() {
            println!("\n  {}:", "Sugestões".bold().yellow());
            for suggestion in &self.suggestions {
                if suggestion == "✅ Excelente senha!" {
                    println!("    {}", suggestion.green());
                } else {
                    println!("    • {}", suggestion);
                }
            }
        }
        println!("{}", "─".repeat(50));
    }
}