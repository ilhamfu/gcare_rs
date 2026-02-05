use maud::{html, Markup, Render, DOCTYPE};

use crate::dto::{MedicalCheckupWithPatien, UserForSession};

use self::{auth_template::AuthTemplate, dashboard_template::DashboardTemplate};

use super::Postbody;

mod auth_template;
mod dashboard_template;
mod employee_management;
mod medical_checkup_template;

pub struct AppName {
    pub name: String,
    pub subname: String,
}

impl From<(&str, &str)> for AppName {
    fn from(value: (&str, &str)) -> Self {
        Self {
            name: value.0.to_owned(),
            subname: value.1.to_owned(),
        }
    }
}

pub struct BaseTemplate {}

impl BaseTemplate {
    pub(super) fn assets(&self, file: &str) -> String {
        format!("/assets/{}", file)
    }

    pub(in crate::ui) fn render(
        &self,
        title: &str,
        body: impl Render,
        pre_end: impl Into<Postbody>,
    ) -> Markup {
        let pb = pre_end.into();
        html!(
            (DOCTYPE)
            html lang="en"{
                head {

                    meta charset="UTF-8";
                    meta name="viewport" content="width=device-width, initial-scale=1";
                    link rel="preconnect" href="https://fonts.googleapis.com";
                    link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                    link
                        href="https://fonts.googleapis.com/css2?family=Poppins:ital,wght@0,100;0,200;0,300;0,400;0,500;0,600;0,700;0,800;0,900;1,100;1,200;1,300;1,400;1,500;1,600;1,700;1,800;1,900&display=swap"
                        rel="stylesheet";
                    script src="https://cdn.jsdelivr.net/npm/dayjs@1/dayjs.min.js"{}

                    script src="https://cdn.jsdelivr.net/npm/signature_pad@4.1.7/dist/signature_pad.umd.min.js"{}

                    script src="https://unpkg.com/htmx.org@2.0.2"{}

                    script src="https://unpkg.com/hyperscript.org@0.9.12"{}

                    link href=(self.assets("style.css")) rel="stylesheet";
                    script src=(self.assets("script.js")){}
                    title {(title)}

                    meta
                        name="htmx-config"
                        content=(r#"{
                            "responseHandling":[
                                {"code":"204", "swap": false},
                                {"code":"[23]..", "swap": true},
                                {"code":"422", "swap": true,"swapOverride":"none"},
                                {"code":"[45]..", "swap": false, "error":true},
                                {"code":"...", "swap": true}
                            ]
                        }"#);

                }
                body.w-screen.h-screen {
                    (body)
                    (pb)
                }
            }
        )
    }

    pub fn auth_template(&self) -> AuthTemplate {
        AuthTemplate::new(self)
    }

    pub fn medical_checkup<'a>(
        &'a self,
        user: &'a Option<UserForSession>,
        med: &'a MedicalCheckupWithPatien,
    ) -> DashboardTemplate<'a> {
        DashboardTemplate::medical_checkup(self, user, med)
    }
    pub fn employee_management<'a>(
        &'a self,
        user: &'a Option<UserForSession>,
    ) -> DashboardTemplate<'a> {
        DashboardTemplate::employee_management(self, user)
    }
}
