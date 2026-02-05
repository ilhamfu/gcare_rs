use maud::{html, Markup, PreEscaped, Render};
use tailwind_fuse::*;

use crate::{
    dto::UserForSession,
    ui::{
        components::icons::{BRAND_ICON, LOGOUT_ICON},
        templates::AppName,
    },
};

pub struct SidebarRoute<'a> {
    icon: PreEscaped<&'a str>,
    link: String,
    text: &'a str,
}

impl<'a> SidebarRoute<'a> {
    pub fn new(icon: PreEscaped<&'a str>, link: String, text: &'a str) -> Self {
        Self { icon, link, text }
    }

    pub fn render(self, active: bool) -> Markup {
        html! {
            a
                class=(tw_merge!(
                    "group/sidebar-link flex gap-x-3 items-center group-hover/sidebar:p-1.5 group-hover/sidebar:rounded-3xl group-hover/sidebar:border-2 group-hover/sidebar:border-secondary-light-hover",
                    active.then_some("group-hover/sidebar:bg-secondary-light group-hover/sidebar:border-secondary-light icon-active")
                ))
                href=(self.link)
                {
                div
                    class=(tw_merge!(
                    "p-1.5 bg-white rounded-2xl grid grid-cols-1 grid-rows-1  border-2 border-primary-light relative w-12 h-12 transition-all shrink-0 group-hover/sidebar-link:shadow-sidebar",
                    "before:content-[''] before:absolute before:bg-primary-light before:w-0.5 before:h-3  before:z-10 before:left-0.5 before:self-center before:opacity-0 before:transition-opacity",
                    "after:-z-10 after:content-[''] after:bg-[#f0fc99b] after:left-0 after:-ml-0.5 after:w-[14px] after:h-[14px] after:self-center after:blur-sm after:bg-blend-multiply after:opacity-0 after:transition-opacity",
                    active.then_some( "bg-primary-dark-active border-primary-dark-active before:opacity-100 after:opacity-100")
                    ))
                {
                    div ."group/icon"
                    .active[active]{
                        (self.icon)
                    }
                }
                span
                    class=(tw_merge!(
                    "text-tertiary-default text-nowrap hidden group-hover/sidebar:block",
                    active.then_some("font-bold"))){
                    (self.text)
                }

            }
        }
    }
}

pub struct Sidebar<'a> {
    routes: Vec<SidebarRoute<'a>>,
    app: AppName,
    user: &'a Option<UserForSession>,
}

impl<'a> Sidebar<'a> {
    pub fn new(app: AppName, user: &'a Option<UserForSession>) -> Self {
        Self {
            routes: Default::default(),
            app,
            user,
        }
    }

    pub fn add_route(&mut self, icon: PreEscaped<&'a str>, link: String, text: &'a str) {
        self.routes.push(SidebarRoute::new(icon, link, text));
    }

    pub fn render(self, active: usize) -> Markup {
        html! {
            div
                class="sticky top-0 left-0 flex flex-col min-h-screen transition-all overflow-x-hidden w-24 bg-white hover:w-80 group/sidebar"
                role="presentation"
            {
                div class="mx-5 my-7"{
                    a href="" class="flex gap-x-4 items-center" {
                        div
                            class="border-primary-light p-1.5 border-2 rounded-2xl base-14 shrink-0 w-14 h-14" { (PreEscaped(BRAND_ICON)) }
                        div class="flex-col gap-y-1 hidden group-hover/sidebar:flex"{
                            h1 class="text-tertiary-default font-bold text-xl break-keep text-nowrap"{
                                (self.app.name)
                            }
                            div class="border border-tertiary-default rounded-full px-2.5"{
                                h2 class="text-2xs text-tertiary-default break-keep text-nowrap"{
                                    (self.app.subname)
                                }
                            }
                        }
                    }
                }
                div class="flex flex-col gap-y-6 group-hover:gap-y-1 px-6"{
                    @for (index,link) in self.routes.into_iter().enumerate(){
                        (link.render((active)==index+1))
                    }

                }
                @if let Some(user)=self.user {
                    div class="flex-1 flex flex-col justify-end gap-y-6 my-10 mx-7.5"{
                        a class="flex items-center gap-x-2 px-[30px]" href="/akun/me"{
                            img
                                src="https://picsum.photos/200/200"
                                alt=""
                                class="h-9 w-9 rounded-full shrink-0";
                            span
                                class="hidden group-hover/sidebar:block text-nowrap text-tertiary-default font-bold"{
                                (user.username)
                            }
                        }

                        form action="/logout" method="POST"{
                            button type="submit" class="px-[30px]"{
                                div class="w-9 h-9"{ (PreEscaped(LOGOUT_ICON)) }
                            }
                        }
                    }
                }
            }
        }
    }
}
