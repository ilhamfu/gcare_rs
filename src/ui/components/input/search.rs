use maud::{html, Markup, PreEscaped};
use tailwind_fuse::{IntoBuilder, IntoTailwindClass};

use crate::ui::components::icons::SEARCH_ICON;
use crate::ui::components::input::{InputClass, InputTextClass};
use crate::ui::components::CHECKMARK_ICON;
use crate::util::setter;

use super::InputSizeClass;

pub struct SearchInput<'a> {
    size: InputSizeClass,
    id: Option<&'a str>,
    name: Option<&'a str>,
    placeholder: Option<&'a str>,
    disabled: bool,

    hyperscript: Option<&'a str>,
}

impl<'a> Default for SearchInput<'a> {
    fn default() -> Self {
        Self {
            size: InputSizeClass::Md,
            id: None,
            disabled: false,
            name: None,
            placeholder: None,
            hyperscript: None,
        }
    }
}

#[allow(dead_code)]
impl<'a> SearchInput<'a> {
    setter!(@default md,size:InputSizeClass::Md);
    setter!(@default sm,size:InputSizeClass::Sm);

    setter!(id:&'a str;some);
    setter!(placeholder:&'a str;some);
    setter!(name:&'a str;some);
    setter!(hyperscript:&'a str;some);
    setter!(disabled:bool);

    pub fn render(self, value: Option<&'a str>) -> Markup {
        html! {
            label
                class=(InputClass::builder().size(self.size).to_class()){
                .w-5.h-5 {
                    (PreEscaped(SEARCH_ICON))
                }
                input
                    class=(InputTextClass::builder().size(self.size.into()).to_class())
                    id=[self.id]
                    name=[self.name]
                    value=[value]
                    placeholder=[self.placeholder]
                    disabled[self.disabled]
                    type="search"
                    "_"=[self.hyperscript];
            }
        }
    }
}
