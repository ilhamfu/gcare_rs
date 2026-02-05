use tailwind_fuse::*;

mod base;
mod button_link;

pub use base::*;
pub use button_link::*;

#[derive(TwClass)]
#[tw(
    class = "flex justify-center items-center gap-x-2 px-4 group hover:shadow-lg hover:disabled:shadow-none active:shadow-none transition-all border"
)]
pub struct ButtonClass {
    size: ButtonSizeClass,
    variant: ButtonVariantClass,
}

#[derive(TwVariant)]
pub enum ButtonSizeClass {
    #[tw(class = "py-2 rounded-xl")]
    Sm,
    #[tw(default, class = "py-3 rounded-2xl")]
    Md,
    #[tw(class = "py-3 rounded-3xl")]
    Lg,
}

#[derive(TwVariant)]
pub enum ButtonVariantClass {
    #[tw(
        default,
        class = "bg-tertiary-default border-tertiary-default text-white hover:bg-tertiary-hover hover:border-tertiary-hover active:bg-tertiary-active active:border-tertiary-active disabled:bg-grey-100 disabled:border-grey-100"
    )]
    Primary,
    #[tw(class = "bg-grey-100 border-grey-100 text-tertiary-default active:bg-grey-200")]
    Secondary,
    #[tw(
        class = "bg-secondary-default border-secondary-default text-tertiary-default hover:bg-secondary-light-hover hover:border-secondary-light-hover active:bg-secondary-hover active:border-secondary-hover disabled:bg-grey-100 disabled:border-grey-100"
    )]
    Tertiary,
    #[tw(
        class = "bg-white border-tertiary-default text-tertiary-default active:bg-tertiary-light-active disabled:border-grey-400"
    )]
    Outline,
    #[tw(
        class = "bg-white border-alert-negative text-alert-negative active:bg-alert-negative-light disabled:border-grey-400"
    )]
    OutlineDanger,
    #[tw(
        class = "bg-white border-white text-tertiary-default active:bg-tertiary-light-active active:border-tertiary-light-active"
    )]
    Ghost,
    #[tw(
        class = "bg-white border-white text-tertiary-default hover:shadow-none hover:text-secondary-default active:text-tertiary-default"
    )]
    Text,
}

#[derive(TwClass)]
#[tw(
    class = "stroke-current fill-current group-disabled:stroke-grey-400 group-disabled:fill-stroke-grey-400"
)]
pub struct ButtonIconClass {
    size: ButtonIconSizeClass,
}

#[derive(TwVariant)]
pub enum ButtonIconSizeClass {
    #[tw(class = "h-4 w-4")]
    Sm,
    #[tw(default, class = "h-5 w-5")]
    Md,
    #[tw(class = "h-6 w-6")]
    Lg,
}

impl From<ButtonSizeClass> for ButtonIconSizeClass {
    fn from(value: ButtonSizeClass) -> Self {
        match value {
            ButtonSizeClass::Sm => ButtonIconSizeClass::Sm,
            ButtonSizeClass::Md => ButtonIconSizeClass::Md,
            ButtonSizeClass::Lg => ButtonIconSizeClass::Lg,
        }
    }
}

#[derive(TwClass)]
#[tw(class = "font-bold text-center text-inherit group-disabled:text-grey-400 empty:hidden")]
pub struct ButtonTextClass {
    size: ButtonTextSizeClass,
}

#[derive(TwVariant)]
pub enum ButtonTextSizeClass {
    #[tw(class = "text-sm")]
    Sm,
    #[tw(default, class = "text-base")]
    Md,
    #[tw(class = "text-lg")]
    Lg,
}
impl From<ButtonSizeClass> for ButtonTextSizeClass {
    fn from(value: ButtonSizeClass) -> Self {
        match value {
            ButtonSizeClass::Sm => Self::Sm,
            ButtonSizeClass::Md => Self::Md,
            ButtonSizeClass::Lg => Self::Lg,
        }
    }
}
