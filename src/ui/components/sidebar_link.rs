use maud::{html, Markup, PreEscaped};
pub use tailwind_fuse::tw_merge;

pub fn create_sidebar_link(link: &str, label: &str, active: bool, icon: Option<Markup>) -> Markup {
    let icon = icon.unwrap_or(PreEscaped("".to_owned()));
    html! {
        a
            class=(tw_merge!(
                "group/sidebar-link flex gap-x-3 items-center group-hover/sidebar:p-1.5 group-hover/sidebar:rounded-3xl group-hover/sidebar:border-2 group-hover/sidebar:border-secondary-light-hover",
                active.then_some("group-hover/sidebar:bg-secondary-light group-hover/sidebar:border-secondary-light icon-active")
            ))
            href=(link)
            {
            div
                class=(tw_merge!(
                "p-1.5 bg-white rounded-2xl grid grid-cols-1 grid-rows-1  border-2 border-primary-light relative w-12 h-12 transition-all shrink-0 group-hover/sidebar-link:shadow-sidebar",
                "before:content-[''] before:absolute before:bg-primary-light before:w-0.5 before:h-3  before:z-10 before:left-0.5 before:self-center before:opacity-0 before:transition-opacity",
                "after:-z-10 after:content-[''] after:bg-[#f0fc99b] after:left-0 after:-ml-0.5 after:w-[14px] after:h-[14px] after:self-center after:blur-sm after:bg-blend-multiply after:opacity-0 after:transition-opacity",
                active.then_some( "bg-primary-dark-active border-primary-dark-active before:opacity-100 after:opacity-100")
                ))
            {
                (icon)
            }
            span
                class=(tw_merge!(
                "text-tertiary-default text-nowrap hidden group-hover/sidebar:block",
                active.then_some("font-bold"))){
                (label)
            }

        }
    }
}
