use chrono::{Datelike, NaiveDate};
use maud::{html, Markup, PreEscaped};

use crate::ui::{components::icons::TRASH_ICON, templates::BaseTemplate};

const MONTHS_NAME: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "July",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

use super::create_employee_detail_template;

pub fn create_employee_scheduling_page(
    template: &BaseTemplate,
    user: &Option<SessionUser>,
    emp: EmployeeDep<Option<EmployeeDep<Option<i32>>>>,
    date: NaiveDate,
) -> Markup {
    let date = date.with_day(1).unwrap();
    let day_len = date
        .checked_add_months(chrono::Months::new(1))
        .and_then(|date| date.checked_sub_days(chrono::Days::new(1)))
        .map(|item| item.day())
        .unwrap();
    let weekday = date.weekday() as u8;

    let body = html! {
        .flex.px-4.gap-y-4.flex-col.pb-8{
            .grid.grid-cols-4.gap-x-2{
                ul
                    .bg-white.rounded-lg.shadow-xl.col-span-3
                    .border.border-grey-200
                    .grid.grid-cols-5.gap-x-2
                    .px-3.py-2
                    data-for="schedule-templates"
                    #schedule-templates
                    "_"="install ScheduleTemplate(main:me,template:#tmpt-schedule-template)"
                {
                    li .col-start-5.px-2.py-1.bg-primary-dark.flex.gap-x-1.rounded data-for="schedule-template-rest"{
                        .flex.flex-col.text-center.gap-y-1.rounded-lg.flex-1{
                            .flex-1.bg-white.font-bold.rounded.grid.place-items-center {
                                span{"Libur"}
                            }
                        }
                    }
                }

                template #tmpt-schedule-template {
                    li .px-2.py-1.bg-primary-dark.flex.gap-x-1.rounded data-for="schedule-template" {
                        .flex.flex-col.text-center.gap-y-1.rounded-lg.flex-1{
                            .flex-1.bg-white.font-bold.rounded-t.grid.place-items-center {
                                span data-for="schedule-template-start-date"{}
                            }
                            .flex-1.bg-white.font-bold.rounded-b.grid.place-items-center {
                                 span data-for="schedule-template-end-date"{}
                            }
                        }
                        button
                            .rounded.bg-white.stroke-red-400.flex.items-center
                            data-for="schedule-template-remove-button"
                            type="button" {
                            .w-6.h-6{
                                (PreEscaped(TRASH_ICON))
                            }
                        }
                    }
                }

                form
                    .bg-white.rounded-xl.shadow-xl.px-3.py-2
                    .grid.grid-cols-2.grid-rows-2.p-1
                    "_"="install ScheduleTemplateForm(main: me)"
                {
                    input type="time" id="schedule-template-start-time" required
                        .rounded.px-2.py-1.border.border-grey-400;
                    input type="time" id="schedule-template-end-time" required
                        .rounded.px-2.py-1.border.border-grey-400;
                    button type="submit" .col-span-2{"Tambah Template"}
                }
            }
            .flex-1{

                template #tmpt-schedule-rest {
                    div .bg-secondary-default.flex.gap-x-1.rounded data-for="schedule-view-inner" {
                        .flex.flex-col.text-center.gap-y-1.rounded-lg.flex-1{
                            .bg-white.font-bold.rounded{
                                "Libur"
                            }
                        }
                        button
                            .rounded.bg-white.gap-x-2.stroke-red-400.flex.items-center
                            data-for="schedule-remove-button"
                            type="button" {
                            .w-6.h-6{
                                (PreEscaped(TRASH_ICON))
                            }
                        }
                    }
                }
                template #tmpt-schedule {
                    div .bg-secondary-default.flex.gap-x-1.rounded data-for="schedule-view-inner" {
                        .grid.grid-rows-2.text-center.gap-y-1.rounded-lg.flex-1{
                            .bg-white.font-bold.rounded-t.grid.place-items-center{
                                span data-for="schedule-start-date" {}
                            }
                            .bg-white.font-bold.rounded-b.grid.place-items-center{
                                span data-for="schedule-end-date"{}
                            }
                        }
                        button
                            .rounded.bg-white.gap-x-2.stroke-red-400.flex.items-center
                            data-for="schedule-remove-button"
                            type="button" {
                            .w-6.h-6{
                                (PreEscaped(TRASH_ICON))
                            }
                        }
                    }
                }
                .flex-1.grid.grid-cols-7.grid-rows-auto.gap-y-4{
                    .grid.grid-cols-subgrid.col-span-full.gap-x-4{
                        button .rounded-l-xl.px-3.py-2.bg-primary-dark.text-white.font-bold {"Prev"}
                        .col-span-5.grid.place-items-center.border.border-grey-200.bg-white.shadow-lg.text-lg.font-bold{
                            span {(MONTHS_NAME[date.month0() as usize]) " " (date.year())}
                        }
                        button .rounded-r-xl.px-3.py-2.bg-primary-dark.text-white.font-bold {"Next"}

                    }
                    ul.grid.grid-cols-subgrid.col-span-7
                        .border.border-grey-200
                        .text-center.font-bold.px-1.py-2.bg-white
                        .rounded-lg
                    {
                        li {"Senin"}
                        li {"Selasa"}
                        li {"Rabu"}
                        li {"Kamis"}
                        li {"Jum'at"}
                        li {"Sabtu"}
                        li {"Minggu"}
                    }
                    ul.grid.grid-cols-subgrid.col-span-7
                        .gap-2
                        .p-1.border.border-grey-200
                        .bg-white.rounded.shadow-lg
                        #schedules
                        data-for="schedules"
                        "_"="install ScheduleList(main:me,template:#tmpt-schedule,restTemplate:#tmpt-schedule-rest)"
                    {
                        li.flex.flex-col.bg-secondary-default.p-1.gap-y-1.rounded
                            style=(format!("grid-column-start:{};grid-column-end:{}",weekday+1,weekday+2))
                            ."data-[selected]:ring data-[selected]:ring-secondary-default data-[selected]:ring-offset-2"
                            data-for="schedule"
                            data-selected="true"
                        {
                            .bg-white.text-center.rounded.font-bold{"1"}
                            div ."h-[3.75rem]".grid.place-items-stretch data-for="schedule-view"{ }
                        }
                        @for i in 2..=day_len {
                            li.flex.flex-col.bg-secondary-default.p-1.gap-y-1.rounded
                                ."data-[selected]:ring data-[selected]:ring-secondary-default data-[selected]:ring-offset-2"
                                data-for="schedule"
                            {
                                .bg-white.rounded.text-center.font-bold{(i)}
                                div ."h-[3.75rem]".grid.place-items-stretch data-for="schedule-view"{ }
                            }
                        }
                    }
                }
            }
            .border.border-grey-200.shadow-xl.p-1 {
                "Hello World"
            }
        }
    };

    create_employee_detail_template(template, user, 1, "Atur Jadwal | Pegawai", &emp, body, ())
}
