use maud::{html, Markup};

use crate::util::setter;

#[derive(Default)]
pub struct SelectChoice<'a> {
    id: Option<&'a str>,
    name: Option<&'a str>,
    placeholder: Option<&'a str>,
}

impl<'a> SelectChoice<'a> {
    setter!(id:&'a str;some);
    setter!(name:&'a str;some);
    setter!(placeholder:&'a str;some);

    pub fn render(self, items: &'a [(String, String)]) -> Markup {
        let v = items.iter();
        html! {
            select
                id=[self.id]
                name=[self.name]
                data-placeholder=[self.placeholder]

            {
                @for item in v{
                    option value=(item.1) {(item.0)}
                }
            }
        }
    }
}
