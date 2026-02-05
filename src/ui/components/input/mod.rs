mod checkbox;
mod datetime;
#[allow(clippy::module_inception)]
mod input;
mod password;
mod radio;
mod radio_button;
mod search;
mod select;
mod select_choice;
mod text_area;

pub use checkbox::*;
pub use datetime::*;
pub use input::*;
pub use password::*;
pub use radio::*;
pub use radio_button::*;
pub use search::*;
pub use select::*;
pub use select_choice::*;
pub use text_area::*;

use tailwind_fuse::*;

#[derive(TwClass)]
#[tw(class = "
        border border-grey-600 bg-white 
        px-3 flex items-center gap-x-2 
        group/input 
        focus-within:border-secondary-default 
        has-[:not(:focus):not(:placeholder-shown):invalid]:border-alert-negative 
        has-[.invalid]:has-[:not(:focus):not(:placeholder-shown)]:border-alert-negative 
        has-[:disabled]:border-grey-400")]
struct InputClass {
    size: InputSizeClass,
}

#[derive(TwClass)]
#[tw(class = "w-full focus:outline-none flex-1 disabled:bg-transparent disabled:text-grey-400")]
struct InputTextClass {
    size: InputTextSizeClass,
}

#[derive(TwVariant)]
enum InputSizeClass {
    #[tw(default, class = "py-3 rounded-xl")]
    Md,
    #[tw(class = "py-2 rounded-lg")]
    Sm,
}

#[derive(TwVariant)]
enum InputTextSizeClass {
    #[tw(default, class = "text-base")]
    Md,
    #[tw(class = "text-sm")]
    Sm,
}

impl From<InputSizeClass> for InputTextSizeClass {
    fn from(value: InputSizeClass) -> Self {
        match value {
            InputSizeClass::Md => Self::Md,
            InputSizeClass::Sm => Self::Sm,
        }
    }
}
