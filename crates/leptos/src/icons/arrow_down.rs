use leptos::prelude::*;

#[component]
pub fn ArrowDown(
    #[prop(into, optional, default = 1)] size: i32,
    #[prop(into, default = "".to_string())] class: String,
) -> impl IntoView {
    view! {
        <svg
            width=9 * size
            height=6 * size
            viewBox="0 0 9 6"
            fill="none"
            class=class
            xmlns="http://www.w3.org/2000/svg"
        >
            <path d="M1.25 1.25L4.16667 4.16667L7.08333 1.25" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" stroke="currentColor" />
        </svg>
    }
}
