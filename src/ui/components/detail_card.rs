use maud::{html, Render};

pub struct DetailCard {
    size: Size,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Size {
    Lg,
    Md,
    Sm,
    Xs,
    Xxs,
}
#[allow(dead_code)]
impl DetailCard {
    pub fn xxs() -> Self {
        Self { size: Size::Xxs }
    }
    pub fn xs() -> Self {
        Self { size: Size::Xs }
    }
    pub fn sm() -> Self {
        Self { size: Size::Sm }
    }
    pub fn md() -> Self {
        Self { size: Size::Md }
    }
    pub fn lg() -> Self {
        Self { size: Size::Lg }
    }

    pub fn render(self, label: impl Render, detail: &str) -> impl Render {
        let (label_size, detail_size) = match self.size {
            Size::Lg => ("text-base", "text-lg"),
            Size::Md => ("text-sm", "text-base"),
            Size::Sm => ("text-sm", "text-xs"),
            Size::Xs => ("text-2xs", "text-2xs"),
            Size::Xxs => ("text-3xs", "text-3xs"),
        };
        html! {
            .flex.flex-col{
                span.(label_size)  {(label)}
                .flex-1.items-center.flex {
                    span.font-semibold.(detail_size){(detail)}
                }
            }
        }
    }
}
