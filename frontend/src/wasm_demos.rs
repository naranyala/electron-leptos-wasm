use leptos::*;

#[component]
pub fn FibonacciDemo() -> impl IntoView {
    let (input, set_input) = create_signal(0);
    let result = create_memo(move |_| {
        let n = input.get();
        if n == 0 { return "0".to_string(); }
        if n == 1 { return "1".to_string(); }
        
        let mut a = 0;
        let mut b = 1;
        for _ in 2..=n {
            let temp = a + b;
            a = b;
            b = temp;
        }
        b.to_string()
    });

    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col gap-2">
                <label class="text-sm font-medium text-gray-700">"Enter N:"</label>
                <input 
                    type="number" 
                    class="p-2 border border-gray-300 rounded-md" 
                    on:input=move |ev| {
                        set_input.set(event_target_value(&ev).parse::<u32>().unwrap_or(0));
                    }
                />
            </div>
            <div class="p-4 bg-indigo-50 rounded-md border border-indigo-100">
                <span class="text-sm text-indigo-600 font-medium">"Result:"</span>
                <div class="text-2xl font-bold text-indigo-800">{move || result.get()}</div>
            </div>
        </div>
    }
}

#[component]
pub fn PalindromeDemo() -> impl IntoView {
    let (input, set_input) = create_signal("".to_string());
    let is_palindrome = create_memo(move |_| {
        let s = input.get().to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
        if s.is_empty() { return "Please enter some text".to_string(); }
        let reversed: String = s.chars().rev().collect();
        if s == reversed { "✅ Yes, it's a palindrome!".to_string() } else { "❌ No, it's not a palindrome.".to_string() }
    });

    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col gap-2">
                <label class="text-sm font-medium text-gray-700">"Enter text:"</label>
                <input 
                    type="text" 
                    class="p-2 border border-gray-300 rounded-md" 
                    on:input=move |ev| {
                        set_input.set(event_target_value(&ev));
                    }
                />
            </div>
            <div class="p-4 bg-green-50 rounded-md border border-green-100">
                <div class="text-lg font-medium text-green-800">{move || is_palindrome.get()}</div>
            </div>
        </div>
    }
}

#[component]
pub fn PrimeDemo() -> impl IntoView {
    let (limit, set_limit) = create_signal(100);
    let primes = create_memo(move |_| {
        let n = limit.get();
        let mut result = Vec::new();
        for i in 2..=n {
            let mut is_prime = true;
            for j in 2..=((i as f64).sqrt() as u32) {
                if i % j == 0 {
                    is_prime = false;
                    break;
                }
            }
            if is_prime { result.push(i); }
        }
        result.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ")
    });

    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col gap-2">
                <label class="text-sm font-medium text-gray-700">"Find primes up to:"</label>
                <input 
                    type="number" 
                    class="p-2 border border-gray-300 rounded-md" 
                    on:input=move |ev| {
                        set_limit.set(event_target_value(&ev).parse::<u32>().unwrap_or(100));
                    }
                />
            </div>
            <div class="p-4 bg-yellow-50 rounded-md border border-yellow-100 max-h-60 overflow-y-auto">
                <span class="text-sm text-yellow-600 font-medium">"Primes:"</span>
                <div class="text-sm font-mono text-yellow-800 break-all">{move || primes.get()}</div>
            </div>
        </div>
    }
}

#[component]
pub fn StringUtilsDemo() -> impl IntoView {
    let (input, set_input) = create_signal("Hello World".to_string());
    
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col gap-2">
                <label class="text-sm font-medium text-gray-700">"Enter text:"</label>
                <input 
                    type="text" 
                    class="p-2 border border-gray-300 rounded-md" 
                    on:input=move |ev| {
                        set_input.set(event_target_value(&ev));
                    }
                />
            </div>
            <div class="grid grid-cols-1 gap-2">
                <div class="p-2 bg-gray-100 rounded flex justify-between">
                    <span class="text-xs font-bold uppercase text-gray-500">"Uppercase"</span>
                    <span class="text-sm">{move || input.get().to_uppercase()}</span>
                </div>
                <div class="p-2 bg-gray-100 rounded flex justify-between">
                    <span class="text-xs font-bold uppercase text-gray-500">"Lowercase"</span>
                    <span class="text-sm">{move || input.get().to_lowercase()}</span>
                </div>
                <div class="p-2 bg-gray-100 rounded flex justify-between">
                    <span class="text-xs font-bold uppercase text-gray-500">"Reversed"</span>
                    <span class="text-sm">{move || input.get().chars().rev().collect::<String>()}</span>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn Base64Demo() -> impl IntoView {
    let (input, set_input) = create_signal("".to_string());
    let (mode, set_mode) = create_signal(true); // true = encode, false = decode
    
    let result = create_memo(move |_| {
        use base64::{Engine as _, engine::general_purpose};
        let text = input.get();
        if text.is_empty() { return "Waiting for input...".to_string(); }
        
        if mode.get() {
            general_purpose::STANDARD.encode(text)
        } else {
            match general_purpose::STANDARD.decode(text) {
                Ok(bytes) => String::from_utf8(bytes).unwrap_or_else(|_| "Invalid UTF-8".to_string()),
                Err(_) => "Invalid Base64".to_string(),
            }
        }
    });

    view! {
        <div class="flex flex-col gap-4">
            <div class="flex bg-gray-100 p-1 rounded-lg self-start">
                <button 
                    class=move || if mode.get() { "px-3 py-1 bg-white shadow-sm rounded-md text-sm font-medium" } else { "px-3 py-1 text-sm text-gray-500" }
                    on:click=move |_| set_mode.set(true)
                >
                    "Encode"
                </button>
                <button 
                    class=move || if !mode.get() { "px-3 py-1 bg-white shadow-sm rounded-md text-sm font-medium" } else { "px-3 py-1 text-sm text-gray-500" }
                    on:click=move |_| set_mode.set(false)
                >
                    "Decode"
                </button>
            </div>
            <textarea 
                class="p-2 border border-gray-300 rounded-md h-24 text-sm font-mono" 
                placeholder=move || if mode.get() { "Text to encode..." } else { "Base64 to decode..." }
                on:input=move |ev| {
                    set_input.set(event_target_value(&ev));
                }
            />
            <div class="p-4 bg-blue-50 rounded-md border border-blue-100">
                <span class="text-xs font-bold uppercase text-blue-500">"Result"</span>
                <div class="text-sm font-mono text-blue-800 break-all mt-1">{move || result.get()}</div>
            </div>
        </div>
    }
}

#[component]
pub fn PasswordDemo() -> impl IntoView {
    let (length, set_length) = create_signal(16);
    let (include_symbols, set_include_symbols) = create_signal(true);
    let (password, set_password) = create_signal("Click Generate".to_string());
    
    let generate = move |_| {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let charset = if include_symbols.get() {
            "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()_+-=[]{}|;:,.<>?"
        } else {
            "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"
        };
        let charset_bytes = charset.as_bytes();
        let pwd: String = (0..length.get())
            .map(|_| {
                let idx = rng.gen_range(0..charset_bytes.len());
                charset_bytes[idx] as char
            })
            .collect();
        set_password.set(pwd);
    };

    view! {
        <div class="flex flex-col gap-4">
            <div class="flex items-center gap-4">
                <div class="flex flex-col flex-1">
                    <label class="text-xs font-bold text-gray-500 uppercase">"Length: " {move || length.get()}</label>
                    <input 
                        type="range" min="8" max="64" value=move || length.get()
                        on:input=move |ev| set_length.set(event_target_value(&ev).parse().unwrap_or(16))
                    />
                </div>
                <div class="flex items-center gap-2">
                    <input type="checkbox" checked=move || include_symbols.get() on:change=move |_| set_include_symbols.update(|v| *v = !*v) />
                    <label class="text-xs font-bold text-gray-500 uppercase">"Symbols"</label>
                </div>
            </div>
            <button 
                class="w-full py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 transition-colors font-medium"
                on:click=generate
            >
                "Generate Password"
            </button>
            <div class="p-4 bg-gray-50 rounded-md border border-gray-200 flex justify-between items-center">
                <span class="text-lg font-mono text-gray-800 break-all">{move || password.get()}</span>
                <button 
                    class="text-xs bg-gray-200 px-2 py-1 rounded hover:bg-gray-300"
                    on:click=move |_| {
                        let window = web_sys::window().unwrap();
                        let navigator = window.navigator();
                        let clipboard = navigator.clipboard();
                        let _ = clipboard.write_text(&password.get());
                    }
                >
                    "Copy"
                </button>
            </div>
        </div>
    }
}

#[component]
pub fn Sha256Demo() -> impl IntoView {
    let (input, set_input) = create_signal("".to_string());
    let hash = create_memo(move |_| {
        use sha2::{Sha256, Digest};
        let text = input.get();
        if text.is_empty() { return "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(); }
        
        let mut hasher = Sha256::new();
        hasher.update(text.as_bytes());
        let result = hasher.finalize();
        format!("{:x}", result)
    });

    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col gap-2">
                <label class="text-sm font-medium text-gray-700">"Text to hash:"</label>
                <input 
                    type="text" 
                    class="p-2 border border-gray-300 rounded-md" 
                    on:input=move |ev| {
                        set_input.set(event_target_value(&ev));
                    }
                />
            </div>
            <div class="p-4 bg-red-50 rounded-md border border-red-100">
                <span class="text-xs font-bold uppercase text-red-500">"SHA-256"</span>
                <div class="text-xs font-mono text-red-800 break-all mt-1">{move || hash.get()}</div>
            </div>
        </div>
    }
}

#[component]
pub fn ColorDemo() -> impl IntoView {
    let (hex, set_hex) = create_signal("#4f46e5".to_string());
    
    let rgb = create_memo(move |_| {
        let hex_val = hex.get();
        let h = hex_val.trim_start_matches('#');
        if h.len() == 6 {
            let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(0);
            format!("rgb({}, {}, {})", r, g, b)
        } else {
            "Invalid HEX".to_string()
        }
    });

    view! {
        <div class="flex flex-col gap-4">
            <div class="flex gap-4">
                <div class="flex flex-col flex-1 gap-2">
                    <label class="text-sm font-medium text-gray-700">"Hex Color:"</label>
                    <div class="flex gap-2">
                        <input 
                            type="color" 
                            class="h-10 w-10 border-none p-0 rounded-md cursor-pointer"
                            value=move || hex.get()
                            on:input=move |ev| set_hex.set(event_target_value(&ev))
                        />
                        <input 
                            type="text" 
                            class="flex-1 p-2 border border-gray-300 rounded-md font-mono" 
                            value=move || hex.get()
                            on:input=move |ev| set_hex.set(event_target_value(&ev))
                        />
                    </div>
                </div>
            </div>
            <div class="p-4 bg-gray-50 rounded-md border border-gray-200">
                <div class="flex items-center justify-between">
                    <div>
                        <span class="text-xs font-bold uppercase text-gray-500">"RGB Value"</span>
                        <div class="text-lg font-mono text-gray-800">{move || rgb.get()}</div>
                    </div>
                    <div 
                        class="h-12 w-12 rounded-lg shadow-inner border border-gray-200"
                        style:background-color=move || hex.get()
                    ></div>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn JsonFormatterDemo() -> impl IntoView {
    let (input, set_input) = create_signal("".to_string());
    let formatted = create_memo(move |_| {
        let text = input.get();
        if text.is_empty() { return "Waiting for JSON...".to_string(); }
        
        let value: Result<serde_json::Value, _> = serde_json::from_str(&text);
        match value {
            Ok(v) => serde_json::to_string_pretty(&v).unwrap_or_else(|_| "Error formatting".to_string()),
            Err(e) => format!("Invalid JSON: {}", e),
        }
    });

    view! {
        <div class="flex flex-col gap-4">
            <textarea 
                class="p-2 border border-gray-300 rounded-md h-32 text-sm font-mono" 
                placeholder="Paste raw JSON here..."
                on:input=move |ev| {
                    set_input.set(event_target_value(&ev));
                }
            />
            <div class="p-4 bg-purple-50 rounded-md border border-purple-100 max-h-80 overflow-y-auto">
                <span class="text-xs font-bold uppercase text-purple-500">"Formatted JSON"</span>
                <pre class="text-xs font-mono text-purple-800 mt-1">{move || formatted.get()}</pre>
            </div>
        </div>
    }
}
