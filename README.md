# 🔐 Password Strength Checker & Hasher CLI

[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange)](https://rust-lang.org)
[![License](https://img.shields.io/badge/License-MIT-green)](LICENSE)

A secure CLI tool written in Rust that checks password strength and generates cryptographic hashes using Argon2id and Bcrypt.

## ✨ Features

- 📊 **Password Strength Analysis**: Entropy calculation, character diversity, score (0-100)
- 🔐 **Secure Hashing**: Argon2id (recommended) and Bcrypt support
- ✅ **Hash Verification**: Verify passwords against stored hashes
- 🎨 **Colored Output**: Beautiful terminal UI with color coding
- 🛡️ **Error Handling**: Robust error handling with descriptive messages

## 🚀 Quick Start

### Build
```bash
cargo build --release
