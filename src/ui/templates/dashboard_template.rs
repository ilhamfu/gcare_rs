use maud::{html, Markup, PreEscaped, Render};

use crate::{
    dto::{MedicalCheckupWithPatien, UserForSession},
    server::route::{EmployeeListRoute, InitialStudyRoute},
    ui::{
        components::{icons::EDUCATION_ICON, sidebar::Sidebar},
        Postbody,
    },
};

use super::{AppName, BaseTemplate};

pub struct PageTitle<'s> {
    title: &'s str,
    subtitle: Option<&'s str>,
}

pub struct DashboardTemplate<'a> {
    template: &'a BaseTemplate,
    page: PageTitle<'a>,
    sidebar: Sidebar<'a>,
    active_sidebar: usize,
}

impl<'a> DashboardTemplate<'a> {
    pub fn new(
        template: &'a BaseTemplate,
        app: impl Into<AppName>,
        user: &'a Option<UserForSession>,
    ) -> Self {
        Self {
            template,
            page: PageTitle {
                subtitle: None,
                title: "",
            },
            sidebar: Sidebar::new(app.into(), user),
            active_sidebar: 0,
        }
    }

    pub fn medical_checkup(
        template: &'a BaseTemplate,
        user: &'a Option<UserForSession>,
        medical_checkup: &MedicalCheckupWithPatien,
    ) -> Self {
        Self::new(template, ("GCare", "Pemeriksaan"), user)
            .page("Edukase", user.as_ref().map(|user| user.username.as_str()))
            .add_route((
                PreEscaped(EDUCATION_ICON),
                InitialStudyRoute {
                    medical_checkup: medical_checkup.code.to_owned(),
                }
                .to_string(),
                "Edukasi",
            ))
    }
    pub fn employee_management(
        template: &'a BaseTemplate,
        user: &'a Option<UserForSession>,
    ) -> Self {
        Self::new(template, ("GCare", "Kepegawaian"), user).add_route((
            PreEscaped(EDUCATION_ICON),
            EmployeeListRoute.to_string(),
            "Pegawai",
        ))
    }

    pub fn page(mut self, page: &'a str, page_subtitle: Option<&'a str>) -> Self {
        self.page = PageTitle {
            title: page,
            subtitle: page_subtitle,
        };
        self
    }

    pub fn add_route(mut self, (icon, link, text): (PreEscaped<&'a str>, String, &'a str)) -> Self {
        self.sidebar.add_route(icon, link, text);
        self
    }
    pub fn set_active(mut self, active: usize) -> Self {
        self.active_sidebar = active;
        self
    }

    pub fn render(self, title: &str, body: impl Render, pre_end: impl Into<Postbody>) -> Markup {
        let body = html! {
            div class="bg-grey-100 grid grid-cols-[6rem_1fr] grid-rows-[112px_1fr] w-full h-screen"{
                div class="col-start-1 col-end-2 row-span-2 z-10"{
                    (self.sidebar.render(self.active_sidebar))
                }
                div class="col-start-2 col-end-3"{
                    div class="h-[112px] flex items-center px-4 bg-white"{
                        div class="flex-1"{
                            div class="flex items-center gap-x-3"{
                                h1 class="font-bold text-3xl text-tertiary-default"{(self.page.title)}
                                @if let Some(subtile) = self.page.subtitle{
                                    h2 class="bg-primary-default rounded-full px-2.5 text-xs text-white"{(subtile)}
                                }
                            }
                        }
                        div class="shrink-1 flex flex-col"{}
                    }
                }
                div class="col-start-2 col-end-3 row-start-2 row-end-3 bg-white overflow-hidden"{
                    (body)
                }
            }
        };
        self.template.render(title, body, pre_end)
    }
}
