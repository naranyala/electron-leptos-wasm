use leptos::*;

#[component]
pub fn SearchBar(
    placeholder: &'static str,
    on_input: impl Fn(String) + 'static
) -> impl IntoView {
    view! {
        <div class="relative">
            <span class="absolute inset-y-0 left-0 pl-3 flex items-center text-gray-400 text-sm">
                "🔍"
            </span>
            <input 
                type="text" 
                placeholder=placeholder
                class="w-full pl-9 pr-4 py-2 bg-gray-100 border-transparent rounded-md focus:bg-white focus:ring-1 focus:ring-gray-300 outline-none transition-all text-sm"
                on:input=move |ev| {
                    on_input(event_target_value(&ev));
                }
            />
        </div>
    }
}

#[component]
pub fn ErrorOverlay(ctx: crate::state::ErrorContext) -> impl IntoView {
    view! {
        {move || ctx.error.get().map(|msg| {
            view! {
                <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
                    <div class="bg-white p-6 rounded-lg shadow-xl max-w-md w-full border-l-4 border-red-500">
                        <h2 class="text-lg font-bold mb-2">"Error"</h2>
                        <p class="text-gray-600 mb-4 font-mono text-xs">{msg}</p>
                        <button 
                            class="px-4 py-2 bg-gray-800 text-white text-sm rounded hover:bg-gray-700 transition-colors"
                            on:click=move |_| ctx.clear()
                        >
                            "Close"
                        </button>
                    </div>
                </div>
            }
        })}
    }
}
