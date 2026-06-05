use leptos::*;
use crate::models::{MenuItem, MENU_ITEMS};
use crate::state::AppState;
use crate::components::*;
use crate::wasm_demos::*;

#[component]
pub fn DetailView(item: MenuItem, on_back: Callback<()>) -> impl IntoView {
    view! {
        <div class="h-full flex flex-col bg-white">
            // Top Header
            <div class="h-14 border-b border-gray-200 px-4 flex items-center justify-between shrink-0">
                <div class="flex items-center">
                    <button 
                        class="p-2 hover:bg-gray-100 rounded-md transition-colors flex items-center text-sm font-medium text-gray-600"
                        on:click=move |_| on_back.call(())
                    >
                        <span class="mr-2">"⬅️"</span> "Back"
                    </button>
                    <div class="ml-4 h-6 w-px bg-gray-200"></div>
                    <span class="ml-4 font-semibold text-gray-700">{item.name}</span>
                </div>
                <div class="text-xs text-gray-400">
                    "WASM Demo"
                </div>
            </div>

            // Content Area
            <div class="flex-1 overflow-y-auto p-8 animate-in fade-in duration-200">
                <div class="flex items-center mb-6">
                    <span class="text-5xl mr-4">{item.icon}</span>
                    <h2 class="text-3xl font-bold text-gray-800">{item.name}</h2>
                </div>
                <div class="text-gray-600 text-lg leading-relaxed mb-8">
                    {item.description}
                </div>
                <div class="flex-1 border-t border-gray-100 pt-8">
                    <div class="max-w-md">
                        {match item.id {
                            "fibonacci" => view! { <FibonacciDemo /> }.into_view(),
                            "palindrome" => view! { <PalindromeDemo /> }.into_view(),
                            "primes" => view! { <PrimeDemo /> }.into_view(),
                            "strings" => view! { <StringUtilsDemo /> }.into_view(),
                            "base64" => view! { <Base64Demo /> }.into_view(),
                            "password" => view! { <PasswordDemo /> }.into_view(),
                            "sha256" => view! { <Sha256Demo /> }.into_view(),
                            "color" => view! { <ColorDemo /> }.into_view(),
                            "json" => view! { <JsonFormatterDemo /> }.into_view(),
                            _ => view! { 
                                <div class="p-6 bg-gray-50 rounded-lg border border-gray-200 text-gray-500 italic">
                                    "Content for " {item.name} " would be rendered here."
                                </div> 
                            }.into_view(),
                        }}
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn HomeView(state: AppState) -> impl IntoView {
    let filtered_items = create_memo(move |_| {
        let query = state.search_query.get().to_lowercase();
        if query.is_empty() {
            return MENU_ITEMS.to_vec();
        }
        MENU_ITEMS.iter()
            .filter(|item| {
                item.name.to_lowercase().contains(&query) || 
                item.description.to_lowercase().contains(&query)
            })
            .cloned()
            .collect::<Vec<_>>()
    });

    view! {
        <div class="flex flex-col items-center justify-center p-6 transition-all">
            <div class="w-full max-w-2xl pt-16 pb-8 text-center">
                <h1 class="text-xl font-bold text-gray-800 mb-4">"App Launcher"</h1>
                <SearchBar 
                    placeholder="Search..." 
                    on_input=move |val| state.search_query.set(val) 
                />
            </div>
            <div class="grid grid-cols-3 md:grid-cols-4 gap-3 w-full max-w-2xl px-6 pb-16">
                {move || filtered_items.get().into_iter().map(|item| {
                    view! {
                        <div 
                            class="p-4 bg-white border border-gray-200 rounded-lg hover:border-indigo-400 hover:shadow-sm transition-all cursor-pointer flex flex-col items-center text-center"
                            on:click=move |_| state.selected_item.set(Some(item))
                        >
                            <div class="text-3xl mb-2">{item.icon}</div>
                            <div class="flex flex-col items-center text-center overflow-hidden">
                                <h3 class="font-medium text-gray-800 text-sm">{item.name}</h3>
                                <p class="text-[10px] text-gray-400 mt-1 leading-tight">{item.description}</p>
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
