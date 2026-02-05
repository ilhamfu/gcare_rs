use maud::{html, Markup, PreEscaped};
use tailwind_fuse::IntoBuilder;
use tailwind_fuse::IntoTailwindClass;

use crate::ui::components::input::InputClass;
use crate::ui::components::input::InputTextClass;
use crate::ui::components::CHECKMARK_ICON;

use super::InputSizeClass;

pub struct TextArea<'a> {
    size: InputSizeClass,
    id: Option<&'a str>,
    name: Option<&'a str>,
    placeholder: Option<&'a str>,
    input_type: &'a str,
    disabled: bool,

    hyperscript: Option<&'a str>,
}

#[allow(dead_code)]
impl<'a> TextArea<'a> {
    pub fn md() -> Self {
        Self {
            size: InputSizeClass::Md,
            input_type: "text",
            id: None,
            disabled: false,
            name: None,
            placeholder: None,
            hyperscript: None,
        }
    }
    pub fn sm() -> Self {
        Self {
            disabled: false,
            size: InputSizeClass::Sm,
            input_type: "text",
            id: None,
            name: None,
            placeholder: None,
            hyperscript: None,
        }
    }
    pub fn id(mut self, value: &'a str) -> Self {
        self.id = Some(value);
        self
    }
    pub fn placeholder(mut self, value: &'a str) -> Self {
        self.placeholder = Some(value);
        self
    }

    pub fn name(mut self, value: &'a str) -> Self {
        self.name = Some(value);
        self
    }
    pub fn input_type(mut self, value: &'a str) -> Self {
        self.input_type = value;
        self
    }

    pub fn hyperscript(mut self, value: &'a str) -> Self {
        self.hyperscript = Some(value);
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    pub fn render(self, icon: Option<Markup>, value: Option<&'a str>) -> Markup {
        html! {
            label
                class=(InputClass::builder().size(self.size).to_class()){

                @if let Some(val) = icon {
                    .w-5.h-5 {
                        (val)
                    }
                }
                textarea
                    class=(InputTextClass::builder().size(self.size.into()).to_class())
                    id=[self.id]
                    name=[self.name]
                    placeholder=[self.placeholder]
                    disabled[self.disabled]
                    rows="5"
                    type=(self.input_type)
                    "_"=[self.hyperscript]{
                    (value.unwrap_or_default())
                }
                div
                    .w-5.h-5.hidden
                    ."group-has-[:not(:focus):not(:placeholder-shown):valid]/input:block"
                {
                    (PreEscaped(CHECKMARK_ICON))
                }
            }
        }
    }
}
