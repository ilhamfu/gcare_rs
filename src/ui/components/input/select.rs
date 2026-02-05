use maud::{html, Markup, PreEscaped};

use crate::util::setter;
pub const CHEVRON_TOP: &str = r##"<svg viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg"> <rect width="20" height="20" rx="10" fill="#F6F6F6" /> <path d="M7.5 15L12.5 10L7.5 5" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" /> </svg>"##;

#[derive(Debug, Default)]
enum SelectSize {
    #[default]
    Md,
    Sm,
}

#[derive(Debug, Default)]
pub struct Select<'a> {
    id: Option<&'a str>,
    name: Option<&'a str>,
    size: SelectSize,
}

impl<'a> Select<'a> {
    setter!(@default md,size:SelectSize::Md);
    setter!(@default sm,size:SelectSize::Sm);

    setter!(id:&'a str;some);
    setter!(name:&'a str;some);

    pub fn render(self, values: &'a [(&'a str, &'a str)], seleted: Option<&'a str>) -> Markup {
        let v = values.iter();

        let opt = if let Some(selected) = seleted {
            html! {
                @for (item,sel) in v.map(|item|(item,selected==item.0)){
                    option value=(item.0) selected[sel] {(item.1)}
                }
            }
        } else {
            html! {
                @for item in v{
                    option value=(item.0) {(item.1)}
                }
            }
        };
        html! {
            label.grid.grid-cols-1.grid-rows-1.relative."group/select"{
                select
                    .col-start-1.col-end-2.row-start-1.row-end-2
                    .bg-white.appearance-none

                    .border.border-grey-600.px-3
                    .justify-end.items-center.gap-x-2
                    ."group-focus:border-secondary".w-full
                    .px-2.py-3.rounded-xl
                    .mr-5
                    id=[self.id]
                    name=[self.name]

                {
                    (opt)
                }
                div
                    .w-5.h-5
                    .col-start-1.col-end-2.row-start-1.row-end-2.self-center.justify-self-end.z-10
                    .mr-2.rounded-full.bg-primary-light.stroke-secondary-default
                    .transition-transform."group-has-[:open]/select:-rotate-90" {
                    (PreEscaped(CHEVRON_TOP))
                }
            }
        }
    }
}
