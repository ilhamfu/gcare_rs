use chrono::Local;
use maud::{html, Markup, PreEscaped};
use tailwind_fuse::IntoBuilder;
use tailwind_fuse::IntoTailwindClass;

use crate::ui::components::icons::CALENDAR_ICON;
use crate::ui::components::icons::TODAY_ICON;
use crate::ui::components::input::{InputClass, InputTextClass};
use crate::util::setter;

use super::InputSizeClass;

pub struct DateTimeInput<'a> {
    size: InputSizeClass,
    date_id: Option<&'a str>,
    date_name: Option<&'a str>,
    time_id: Option<&'a str>,
    time_name: Option<&'a str>,
    placeholder: Option<&'a str>,
    disabled: bool,
    required: bool,
}
impl Default for DateTimeInput<'_> {
    fn default() -> Self {
        Self {
            size: InputSizeClass::Md,
            time_id: None,
            time_name: None,
            date_id: None,
            required: true,
            disabled: false,
            date_name: None,
            placeholder: None,
        }
    }
}
#[allow(dead_code)]
impl<'a> DateTimeInput<'a> {
    setter!(@default md,size:InputSizeClass::Md);
    setter!(@default sm,size:InputSizeClass::Sm);

    setter!(time_id:&'a str;some);
    setter!(time_name:&'a str;some);
    setter!(date_id:&'a str;some);
    setter!(placeholder:&'a str;some);
    setter!(date_name:&'a str;some);
    setter!(disabled:bool);
    setter!(required:bool);

    pub fn render(self) -> Markup {
        let now = Local::now();
        let date = now.format("%Y-%m-%d").to_string();
        let time = now.format("%H:%M").to_string();
        html! {
            .flex.gap-x-2.w-full {
                label class=(InputClass::builder().size(self.size).to_class()) {
                    .w-5.h-5 {
                        (PreEscaped(CALENDAR_ICON))
                    }
                    input
                        class=(InputTextClass::builder().size(self.size.into()).with_class("input"))
                        id=[self.date_id]
                        name=[self.date_name]
                        disabled[self.disabled]
                        value=(date)
                        type="date";
                }

                label class=(InputClass::builder().size(self.size).to_class())
                {
                    .w-5.h-5 {
                        (PreEscaped(CALENDAR_ICON))
                    }
                    input
                        class=(InputTextClass::builder().size(self.size.into()).with_class("input"))
                        id=[self.time_id]
                        name=[self.time_name]
                        disabled[self.disabled]
                        value=(time)
                        type="time";
                }

                button.rounded-lg.bg-secondary-default.fill-white.aspect-square.h-full.p-2
                    type="button"
                {
                    (PreEscaped(TODAY_ICON))
                }
            }
        }
    }
}
