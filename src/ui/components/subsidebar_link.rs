use maud::{html, Render};

pub fn create_subsidebar_link(link: &str, label: &str, active: bool) -> impl Render {
    html! {

        a ."block"."group/subsidebar-link"
            .active[active] href=(link) {
            div class="flex gap-x-2 bg-white"{
                div
                    class="bg-gray-50 relative w-2 before:contents-[''] before:absolute before:inset-0 before:w-full before:h-full before:rounded-full group-[.active]/subsidebar-link:before:bg-secondary-default"{}
                span class="font-bold text-lg my-2.5"{(label)}
            }
        }
    }
}

pub fn create_subsidebar(v: &[(String, &str, bool)]) -> impl Render {
    html! {
        div class="flex flex-col bg-white"{
            @for (link,label,active) in v {
                (create_subsidebar_link(&link,label,*active))
            }
        }
    }
}
