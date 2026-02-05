use maud::{html, Markup, PreEscaped};
use tailwind_fuse::{IntoBuilder, IntoTailwindClass};

use crate::{
    ui::components::button::{
        ButtonClass, ButtonIconClass, ButtonSizeClass, ButtonTextClass, ButtonVariantClass,
    },
    util::setter,
};

pub struct ButtonLink {
    size: ButtonSizeClass,
    variant: ButtonVariantClass,
}
impl Default for ButtonLink {
    fn default() -> Self {
        Self {
            size: ButtonSizeClass::Md,
            variant: ButtonVariantClass::Primary,
        }
    }
}

#[allow(dead_code)]
impl<'a> ButtonLink {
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

    pub fn render(self, label: &'a str, url: &'a str, icon: Option<PreEscaped<&str>>) -> Markup {
        html! {
            a class=(ButtonClass::builder().size(self.size).variant(self.variant).to_class())
                href=(url)
            {
                @if let Some(icon)=icon {
                    div class=(ButtonIconClass::builder().size(self.size.into()).to_class()) { (icon) }
                }
                span class=(ButtonTextClass::builder().size(self.size.into()).to_class()) {(label)}
            }
        }
    }
}
