use leptos::*;

#[derive(Clone, Copy, Debug, PartialEq)]
struct MenuItem {
    name: &'static str,
    icon: &'static str,
    description: &'static str,
}

const MENU_ITEMS: &[MenuItem] = &[
    MenuItem { name: "Dashboard", icon: "📊", description: "Overview of your system and real-time analytics." },
    MenuItem { name: "Settings", icon: "⚙️", description: "Configure application preferences and system behavior." },
    MenuItem { name: "Profile", icon: "👤", description: "Manage your personal information and account settings." },
    MenuItem { name: "Messages", icon: "💬", description: "Chat with other users and manage your conversations." },
    MenuItem { name: "Files", icon: "📁", description: "Browse, upload, and manage your cloud documents." },
    MenuItem { name: "Security", icon: "🛡️", description: "Privacy, firewall, and security authentication settings." },
    MenuItem { name: "Network", icon: "🌐", description: "Monitor connection status, traffic, and IP configurations." },
    MenuItem { name: "Help", icon: "❓", description: "Access documentation, tutorials, and customer support." },
    MenuItem { name: "Cloud", icon: "☁️", description: "Synchronize your data across multiple devices." },
    MenuItem { name: "Logs", icon: "📜", description: "View detailed system application and error logs." },
    MenuItem { name: "API", icon: "🔌", description: "Explore developer tools and available API endpoints." },
    MenuItem { name: "Updates", icon: "🔄", description: "Check for and install the latest software versions." },
];

#[derive(Clone, Copy)]
struct ErrorContext {
    error: RwSignal<Option<String>>,
}

impl ErrorContext {
    fn set_error(&self, msg: impl Into<String>) {
        self.error.set(Some(msg.into()));
    }
    fn clear(&self) {
        self.error.set(None);
    }
}

#[component]
fn DetailView(item: MenuItem) -> impl IntoView {
    view! {
        <div class="h-full flex flex-col p-8 animate-in fade-in duration-200">
            <div class="flex items-center mb-6">
                <span class="text-5xl mr-4">{item.icon}</span>
                <h2 class="text-3xl font-bold text-gray-800">{item.name}</h2>
            </div>
            <div class="text-gray-600 text-lg leading-relaxed mb-8">
                {item.description}
            </div>
            <div class="flex-1 border-t border-gray-100 pt-8">
                <div class="p-6 bg-gray-50 rounded-lg border border-gray-200 text-gray-500 italic">
                    "Content for " {item.name} " would be rendered here."
                </div>
            </div>
        </div>
    }
}

#[component]
fn App() -> impl IntoView {
    let error_ctx = ErrorContext {
        error: create_rw_signal(None),
    };
    provide_context(error_ctx);

    let (search_query, set_search_query) = create_signal(String::new());
    let (selected_item, set_selected_item) = create_signal(None::<MenuItem>);

    let filtered_items = create_memo(move |_| {
        let query = search_query.get().to_lowercase();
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
        <div class="h-screen w-screen bg-white text-gray-900 font-sans overflow-hidden relative flex">
            // Error Overlay
            {move || error_ctx.error.get().map(|msg| {
                view! {
                    <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
                        <div class="bg-white p-6 rounded-lg shadow-xl max-w-md w-full border-l-4 border-red-500">
                            <h2 class="text-lg font-bold mb-2">"Error"</h2>
                            <p class="text-gray-600 mb-4 font-mono text-xs">{msg}</p>
                            <button 
                                class="px-4 py-2 bg-gray-800 text-white text-sm rounded hover:bg-gray-700 transition-colors"
                                on:click=move |_| error_ctx.clear()
                            >
                                "Close"
                            </button>
                        </div>
                    </div>
                }
            })}

            // SIDEBAR / MENU
            <div class=move || if selected_item.get().is_some() { 
                "w-1/2 bg-gray-50 border-r border-gray-200 flex flex-col transition-all" 
            } else { 
                "flex-1 bg-white flex flex-col items-center transition-all" 
            }>
                
                <div class=move || if selected_item.get().is_some() { 
                    "p-4 border-b border-gray-200 shrink-0" 
                } else { 
                    "w-full max-w-2xl pt-16 pb-8 px-6 text-center shrink-0" 
                }>
                    <h1 class="text-xl font-bold text-gray-800 mb-4">"App Launcher"</h1>
                    
                    <div class="relative">
                        <span class="absolute inset-y-0 left-0 pl-3 flex items-center text-gray-400 text-sm">
                            "🔍"
                        </span>
                        <input 
                            type="text" 
                            placeholder="Search..." 
                            class="w-full pl-9 pr-4 py-2 bg-gray-100 border-transparent rounded-md focus:bg-white focus:ring-1 focus:ring-gray-300 outline-none transition-all text-sm"
                            on:input=move |ev| {
                                set_search_query.set(event_target_value(&ev));
                            }
                        />
                    </div>
                </div>

                <div class=move || if selected_item.get().is_some() { 
                    "flex-1 overflow-y-auto p-4 grid grid-cols-2 gap-3" 
                } else { 
                    "grid grid-cols-3 md:grid-cols-4 gap-3 w-full max-w-2xl px-6 pb-16" 
                }>
                    {move || filtered_items.get().into_iter().map(|item| {
                        view! {
                            <div 
                                class=move || if selected_item.get() == Some(item) {
                                    "p-3 bg-indigo-100 border border-indigo-200 text-indigo-700 rounded-lg cursor-pointer flex flex-col items-center text-center transition-all"
                                } else if selected_item.get().is_some() {
                                    "p-3 bg-white border border-gray-200 hover:bg-gray-100 rounded-lg cursor-pointer flex flex-col items-center text-center transition-all text-gray-600"
                                } else {
                                    "p-4 bg-white border border-gray-200 rounded-lg hover:border-indigo-400 hover:shadow-sm transition-all cursor-pointer flex flex-col items-center text-center"
                                }
                                on:click=move |_| {
                                    set_selected_item.set(Some(item));
                                }
                            >
                                <div class=move || if selected_item.get().is_some() {
                                    "text-2xl mb-2"
                                } else {
                                    "text-3xl mb-2"
                                }>
                                    {item.icon}
                                </div>
                                <div class="flex flex-col items-center text-center overflow-hidden">
                                    <h3 class="font-medium truncate w-full text-sm">
                                        {item.name}
                                    </h3>
                                    {move || if selected_item.get().is_none() {
                                        view! { <p class="text-[10px] text-gray-400 mt-1 leading-tight">{item.description}</p> }.into_view()
                                    } else {
                                        view! { <div /> }.into_view()
                                    }}
                                </div>
                            </div>
                        }
                    }).collect_view()}
                </div>
            </div>

            // CONTENT
            {move || if let Some(item) = selected_item.get() {
                view! {
                    <div class="flex-1 bg-white relative">
                        <button 
                            class="absolute top-4 left-4 z-10 px-3 py-1 bg-gray-100 hover:bg-gray-200 rounded text-xs font-medium transition-colors"
                            on:click=move |_| set_selected_item.set(None)
                        >
                            "⬅️ Back"
                        </button>
                        <DetailView item=item />
                    </div>
                }.into_view()
            } else {
                view! { <div /> }.into_view()
            }}
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> })
}
