use serde::{Serialize, Deserialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MenuItem {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub description: &'static str,
}

pub const MENU_ITEMS: &[MenuItem] = &[
    MenuItem { id: "fibonacci", name: "Fibonacci", icon: "🔢", description: "Compute Nth Fibonacci number using Rust WASM." },
    MenuItem { id: "palindrome", name: "Palindrome", icon: "↔️", description: "Check if a string is a palindrome." },
    MenuItem { id: "primes", name: "Prime Finder", icon: "💎", description: "Find all prime numbers up to a limit." },
    MenuItem { id: "strings", name: "String Utils", icon: "🔤", description: "Perform basic string manipulations in Rust." },
    MenuItem { id: "base64", name: "Base64", icon: "📦", description: "Encode or decode strings to/from Base64." },
    MenuItem { id: "password", name: "Password Gen", icon: "🔐", description: "Generate secure random passwords." },
    MenuItem { id: "sha256", name: "SHA-256", icon: "🛡️", description: "Generate SHA-256 cryptographic hashes." },
    MenuItem { id: "color", name: "Color Tools", icon: "🎨", description: "Convert colors between HEX and RGB." },
    MenuItem { id: "json", name: "JSON Format", icon: "JSON", description: "Pretty-print and validate JSON data." },
];
