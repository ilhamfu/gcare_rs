use maud::{html, Markup, PreEscaped};

pub struct Radio<'a> {
    id: Option<&'a str>,
    name: Option<&'a str>,
    value: Option<&'a str>,
    label: Option<&'a str>,
    disabled: bool,
    hyperscript: Option<&'a str>,
}

#[allow(dead_code)]
impl<'a> Radio<'a> {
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
                relative grid items-center justify-start gap-x-2
                focus-within:ring focus-within:ring-secondary-default
                group/radio
                before:content-['']
                before:text-center before:leading-5
                before:text-white
                before:col-start-1 before:col-end-2 before:row-start-1 before:row-end-2
                before:w-5 before:h-5
                before:bg-primary-default before:rounded-full
                has-[:disabled]:before:bg-grey-600
                after:content-['']
                after:text-center after:leading-5
                after:text-white
                after:col-start-1 after:col-end-2 after:row-start-1 after:row-end-2
                after:h-3 after:w-3 after:m-1
                after:rounded-full after:self-center
                has-[:checked]:after:bg-white
            "{
                input class="appearance-none"
                    id=[self.id]
                    name=[self.name]
                    value=[self.value]
                    disabled[self.disabled]
                    checked[checked]
                    "_"=[self.hyperscript.map(PreEscaped)]
                    type="radio" ;
                @if let Some(label)=self.label {
                    span class="text-base col-start-2 col-end-3 row-start-1 row-end-2 select-none group-has-[:disabled]/radio:text-grey-400"{(label)}
                }
            }
        }
    }
}
