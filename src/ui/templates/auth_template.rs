use maud::{html, Markup, Render};

use crate::ui::Postbody;

use super::BaseTemplate;

pub struct AuthTemplate<'a> {
    template: &'a BaseTemplate,
}

impl<'a> std::ops::Deref for AuthTemplate<'a> {
    type Target = BaseTemplate;
    fn deref(&self) -> &Self::Target {
        self.template
    }
}

impl<'a> AuthTemplate<'a> {
    pub fn new(template: &'a BaseTemplate) -> Self {
        Self { template }
    }
    pub fn render(self, title: &str, body: impl Render, pre_end: impl Into<Postbody>) -> Markup {
        let body = html! {
            div class="bg-primary-light w-screen h-screen grid place-items-center"{
                div class="bg-white p-5 rounded-2xl flex gap-x-10"{
                    div class="grid grid-cols-1 grid-rows-1"{
                        img class="col-start-1 col-end-2 row-start-1 row-end-2" src=(self.assets("login-bg.png"));
                        div class="col-start-1 col-end-2 row-start-1 row-end-2 my-auto ml-14 flex flex-col items-start gap-y-5" {
                            h1 class="text-3xl text-tertiary-default font-bold" {
                                "RSU Gladish"
                                br;
                                "Medical Center"
                            }
                            div class="px-4 py-2 rounded-full bg-tertiary-default"{
                                h2 class=" text-white text-lg"{"Layanan Medis Menyenangkan"}
                            }
                        }
                    }
                    div class="flex flex-col px-7"{
                        (body)
                    }
                }
            }
        };
        self.template.render(title, body, pre_end)
    }
}
