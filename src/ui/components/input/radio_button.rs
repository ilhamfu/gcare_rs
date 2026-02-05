use maud::{html, Markup, PreEscaped};

pub struct RadioButton<'a> {
    id: Option<&'a str>,
    name: Option<&'a str>,
    value: Option<&'a str>,
    label: Option<&'a str>,
    disabled: bool,
    hyperscript: Option<&'a str>,
}
#[allow(dead_code)]
impl<'a> RadioButton<'a> {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            value: None,
            label: None,
            disabled: false,
            hyperscript: None,
        }
    }

    pub fn disabled(mut self, val: bool) -> Self {
        self.disabled = val;
        self
    }
    pub fn id(mut self, val: &'a str) -> Self {
        self.id = Some(val);
        self
    }
    pub fn name(mut self, val: &'a str) -> Self {
        self.name = Some(val);
        self
    }
    pub fn value(mut self, val: &'a str) -> Self {
        self.value = Some(val);
        self
    }
    pub fn label(mut self, val: &'a str) -> Self {
        self.label = Some(val);
        self
    }
    pub fn hyperscript(mut self, val: &'a str) -> Self {
        self.hyperscript = Some(val);
        self
    }

    pub fn render(self, checked: bool) -> Markup {
        html! {
            label class="
                py-2 rounded-xl relative flex justify-center items-center gap-x-2 px-4 group hover:shadow-lg hover:disabled:shadow-none active:shadow-none transition-all border 
                bg-white border-tertiary-default text-tertiary-default active:bg-tertiary-light-active disabled:border-grey-400
                has-[:checked]:bg-tertiary-default has-[:checked]:border-tertiary-default has-[:checked]:text-white has-[:checked]:hover:bg-tertiary-hover has-[:checked]:hover:border-tertiary-hover ahas-[:checked]:ctive:bg-tertiary-active has-[:checked]:active:border-tertiary-active
            "{
                input class="appearance-none absolute -z-10 col-start-1 col-end-2 row-start-1 row-end-2"
                    id=[self.id]
                    name=[self.name]
                    value=[self.value]
                    disabled[self.disabled]
                    checked[checked]
                    "_"=[self.hyperscript.map(PreEscaped)]
                    type="radio" ;
                @if let Some(label)=self.label {
                    span class="text-sm font-bold text-center text-inherit"{(label)}
                }
            }
        }
    }
}
