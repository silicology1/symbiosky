use crate::components::navigation::nav::Nav;
use crate::pages::feedpanel::FeedPanel;
use crate::pages::leftpanel::LeftPanel;
use crate::pages::rightpanel::RightPanel;
use leptos::prelude::*;

#[component]
pub fn Homepage() -> impl IntoView {
    view! {
        <main>
            <Nav />
            <div class="max-w-6xl mx-auto px-4 py-6">
                <div class="grid grid-cols-1 md:grid-cols-12 gap-6">
                    <div class="md:col-span-3">
                        <div class="sticky top-20">
                            <LeftPanel />
                        </div>
                    </div>

                    <div class="md:col-span-6">
                        <FeedPanel />
                    </div>

                    <div class="md:col-span-3">
                        <div class="sticky top-20">
                            <RightPanel />
                        </div>
                    </div>
                </div>
            </div>
        </main>
    }
}
