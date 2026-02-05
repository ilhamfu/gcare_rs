use maud::{html, Markup, PreEscaped};
use tailwind_fuse::{IntoBuilder, IntoTailwindClass};

use crate::{
    ui::components::button::{ButtonClass, ButtonIconClass, ButtonTextClass},
    util::setter,
};

use super::{ButtonSizeClass, ButtonVariantClass};

pub struct Button<'a> {
    size: ButtonSizeClass,
    variant: ButtonVariantClass,
    name: Option<&'a str>,
    id: Option<&'a str>,
    value: Option<&'a str>,
    button_type: &'a str,
    disabled: bool,
    hyperscript: Option<&'a str>,
}

impl<'a> Default for Button<'a> {
    fn default() -> Self {
        Self {
            size: ButtonSizeClass::Md,
            variant: ButtonVariantClass::Primary,
            button_type: "button",
            hyperscript: None,
            disabled: false,
            id: None,
            name: None,
            value: None,
        }
    }
}

#[allow(dead_code)]
impl<'a> Button<'a> {
    setter!(@default md,size:ButtonSizeClass::Md);
    setter!(@default sm,size:ButtonSizeClass::Sm);
    setter!(@default lg,size:ButtonSizeClass::Lg);

    setter!(primary,variant:ButtonVariantClass::Primary);
    setter!(secondary,variant:ButtonVariantClass::Secondary);
    setter!(tertiary,variant:ButtonVariantClass::Tertiary);
    setter!(outline,variant:ButtonVariantClass::Outline);
    setter!(outline_danger,variant:ButtonVariantClass::OutlineDanger);
    setter!(ghost,variant:ButtonVariantClass::Ghost);
    setter!(text,variant:ButtonVariantClass::Text);
    setter!(button_type:&'a str);
    setter!(id:&'a str;some);
    setter!(name:&'a str;some);
    setter!(value:&'a str;some);
    setter!(hyperscript:&'a str;some);
    setter!(disabled:bool);

    pub fn render(self, label: &'a str, icon: Option<PreEscaped<&str>>) -> Markup {
        html! {
            button class=(ButtonClass::builder().size(self.size).variant(self.variant).to_class())
            type=(self.button_type)
            name=[self.name]
            disabled[self.disabled]
            id=[self.id]
            value=[self.value]
            "_"=[self.hyperscript.map(PreEscaped)]
            {
                @if let Some(icon)=icon {
                    div class=(ButtonIconClass::builder().size(self.size.into()).to_class()) { (icon) }
                }
                span class=(ButtonTextClass::builder().size(self.size.into()).to_class()) {(label)}
            }
        }
    }
}
