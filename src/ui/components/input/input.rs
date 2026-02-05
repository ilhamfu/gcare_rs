use maud::{html, Markup, PreEscaped};
use tailwind_fuse::{IntoBuilder, IntoTailwindClass};

use crate::ui::components::input::{InputClass, InputTextClass};
use crate::ui::components::CHECKMARK_ICON;
use crate::util::setter;

use super::InputSizeClass;

pub struct Input<'a> {
    size: InputSizeClass,
    id: Option<&'a str>,
    name: Option<&'a str>,
    placeholder: Option<&'a str>,
    input_type: &'a str,
    disabled: bool,
    required: bool,
    min_length: Option<i32>,
    max_length: Option<i32>,
    pattern: Option<&'a str>,

    hyperscript: Option<&'a str>,
}

impl<'a> Default for Input<'a> {
    fn default() -> Self {
        Self {
            size: InputSizeClass::Md,
            input_type: "text",
            required: true,
            id: None,
            disabled: false,
            name: None,
            placeholder: None,
            min_length: None,
            max_length: None,
            pattern: None,
            hyperscript: None,
        }
    }
}

#[allow(dead_code)]
impl<'a> Input<'a> {
    setter!(@default md,size:InputSizeClass::Md);
    setter!(@default sm,size:InputSizeClass::Sm);

    setter!(id:&'a str;some);
    setter!(placeholder:&'a str;some);
    setter!(name:&'a str;some);
    setter!(hyperscript:&'a str;some);
    setter!(pattern:&'a str;some);
    setter!(input_type:&'a str);
    setter!(disabled:bool);
    setter!(required:bool);
    setter!(min_length:i32;some);
    setter!(max_length:i32;some);

    pub fn render(self, icon: Option<Markup>, value: Option<&'a str>) -> Markup {
        html! {
            label
                class=(InputClass::builder().size(self.size).to_class()){

                @if let Some(val) = icon {
                    .w-5.h-5 {
                        (val)
                    }
                }
                input
                    class=(InputTextClass::builder().size(self.size.into()).to_class())
                    id=[self.id]
                    name=[self.name]
                    value=[value]
                    required[self.required]
                    placeholder=[self.placeholder]
                    disabled[self.disabled]
                    min=[self.min_length]
                    max=[self.max_length]
                    pattern=[self.pattern]
                    type=(self.input_type)
                    "_"=[self.hyperscript];
                div
                    .w-5.h-5.hidden
                    ."group-has-[:not(:focus):not(:placeholder-shown):valid]/input:block"
                    ."group-has-[.invalid:not(:focus):not(:placeholder-shown)]/input:hidden"
                {
                    (PreEscaped(CHECKMARK_ICON))
                }
            }
        }
    }
}
