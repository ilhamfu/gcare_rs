use maud::{html, Markup};

use crate::util::setter;

pub struct Checkbox<'a> {
    id: Option<&'a str>,
    name: Option<&'a str>,
    value: Option<&'a str>,
    required: bool,
    label: Option<&'a str>,
    form: Option<&'a str>,
    hyperscript: Option<&'a str>,
}
#[allow(dead_code)]
impl<'a> Checkbox<'a> {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            value: None,
            required: false,
            label: None,
            hyperscript: None,
            form: None,
        }
    }
    setter!(id:&'a str;some);
    setter!(name:&'a str;some);
    setter!(form:&'a str;some);
    setter!(value:&'a str;some);
    setter!(label:&'a str;some);
    setter!(hyperscript:&'a str;some);

    setter!(required:bool);

    pub fn render(self, checked: bool) -> Markup {
        html! {
            label class="relative grid items-center justify-start gap-x-2 has-[:checked]:before:content-['✓'] before:text-center before:leading-5 before:text-white before:col-start-1 before:col-end-2 before:row-start-1 before:row-end-2 before:w-5 before:h-5 before:bg-primary-default before:rounded-md"{
                input class="appearance-none"
                    id=[self.id]
                    name=[self.name]
                    value=[self.value]
                    form=[self.form]
                    required[self.required]
                    checked[checked]
                    "_"=[self.hyperscript]
                    type="checkbox" ;
                @if let Some(label)=self.label {
                    span class="text-base col-start-2 col-end-3 row-start-1 row-end-2 select-none"{(label)}
                }
            }
        }
    }
}
