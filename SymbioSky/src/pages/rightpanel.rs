use leptos::prelude::*;

#[component]
pub fn RightPanel() -> impl IntoView {
    view! {
        <aside class="h-full p-4 space-y-4 bg-gray-50 dark:bg-gray-900 text-gray-800 dark:text-gray-100 transition-colors duration-300">
            <div class="sticky top-4 space-y-6">
                // <!-- Trends Section -->
                <div>
                    <h3 class="text-sm font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wide">
                        "Trends"
                    </h3>
                    <ul class="mt-3 space-y-2 text-sm">
                        <li class="px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 text-gray-800 dark:text-gray-100 transition-colors duration-200 cursor-pointer">
                            "#rustlang"
                        </li>
                        <li class="px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 text-gray-800 dark:text-gray-100 transition-colors duration-200 cursor-pointer">
                            "#leptos"
                        </li>
                        <li class="px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 text-gray-800 dark:text-gray-100 transition-colors duration-200 cursor-pointer">
                            "#webdev"
                        </li>
                    </ul>
                </div>

                // <!-- Who to Follow Section -->
                <div>
                    <h3 class="text-sm font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wide">
                        "Who to follow"
                    </h3>
                    <div class="mt-3 space-y-2">
                        <div class="flex items-center justify-between px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition-colors duration-200">
                            <div class="flex items-center gap-3">
                                <div class="w-8 h-8 rounded-full bg-gradient-to-br from-purple-400 to-indigo-500 text-white flex items-center justify-center font-bold text-xs shadow-sm">
                                    "L"
                                </div>
                                <div class="text-sm">
                                    <div class="font-semibold text-gray-800 dark:text-gray-100">
                                        "Leptos"
                                    </div>
                                    <div class="text-xs text-gray-500 dark:text-gray-400">
                                        "@leptos"
                                    </div>
                                </div>
                            </div>
                            <button class="text-sm px-3 py-1 rounded-lg border border-gray-300 dark:border-gray-700 bg-gray-100 dark:bg-gray-800 hover:bg-gray-200 dark:hover:bg-gray-700 text-gray-800 dark:text-gray-100 transition-colors duration-200">
                                "Follow"
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </aside>
    }
}
