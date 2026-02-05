use maud::{html, Markup, Render};

use crate::util::setter;

#[derive(PartialEq, Eq)]
enum Size {
    Md,
    Sm,
}

pub struct InputWrapper<'a> {
    size: Size,
    label: Option<&'a str>,
    label_for: Option<&'a str>,
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> Default for InputWrapper<'a> {
    fn default() -> Self {
        Self {
            size: Size::Md,
            label: None,
            label_for: None,
            hint: None,
            error: None,
        }
    }
}

#[allow(dead_code)]
impl<'a> InputWrapper<'a> {
    setter!(@default md,size:Size::Md);
    setter!(@default sm,size:Size::Sm);

    setter!(label: &'a str;some);
    setter!(label_for: &'a str;some);
    setter!(hint: &'a str;some);
    setter!(error: Option<&'a str>);

    pub fn render(self, body: impl Render) -> Markup {
        html! {
            .group.flex.flex-col.gap-y-1.relative {
                label
                    ."group-has-[:first-child:disabled]:text-grey-400"
                    ."text-base" [self.size==Size::Md]
                    ."text-sm" [self.size==Size::Sm]
                    for=[self.label_for]
                    {(self.label.unwrap_or_default())}
                (body)
                span
                    #(format!("{}-error",self.label_for.unwrap()))
                    .text-alert-negative
                    .text-sm [self.size==Size::Md]
                    .text-xm [self.size==Size::Sm]
                    ."empty:hidden" {(self.error.unwrap_or_default())}
                span.text-grey-600
                    ."group-has-[:not(:focus]:not(:placeholder-shown):invalid]:text-alert-negative"
                    .text-sm [self.size==Size::Md]
                    .text-xm [self.size==Size::Sm]
                    ."empty:hidden" {(self.hint.unwrap_or_default())}
            }
        }
    }
}
