mod models;
mod state;
mod components;
mod views;
mod wasm_demos;

use leptos::*;
use crate::state::{AppState, ErrorContext};
use crate::components::*;
use crate::views::*;

#[component]
fn App() -> impl IntoView {
    let app_state = AppState::new();
    let error_ctx = ErrorContext::new();
    
    provide_context(app_state);
    provide_context(error_ctx);

    view! {
        <div class="h-screen w-screen bg-white text-gray-900 font-sans overflow-hidden relative flex">
            <ErrorOverlay ctx=error_ctx />
            
            <div class="flex h-full w-full">
                // Main Content Area
                <div class="flex-1 bg-white transition-all overflow-hidden relative">
                    {move || match app_state.selected_item.get() {
                        Some(item) => view! {
                            <DetailView 
                                item=item 
                                on_back=Callback::new(move |_| app_state.selected_item.set(None)) 
                            />
                        }.into_view(),
                        None => view! { 
                            <HomeView state=app_state /> 
                        }.into_view(),
                    }}
                </div>
            </div>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> })
}
