use maud::{html, Markup};

use crate::{server::route::NewUserEmployeeRoute, ui::templates::BaseTemplate};

mod employee;

pub use employee::*;

pub fn create_new_user_page(template: &BaseTemplate) -> Markup {
    template.render(
        "User Baru | GCare",
        html! {
            div class="bg-primary-light w-screen h-screen grid place-items-center overflow-hidden"{
                div class="bg-white p-5 rounded-2xl flex mx-10"{
                    .grid."grid-cols-3"."grid-rows-[1fr,auto]".gap-x-8.gap-y-4{
                        a.row-start-1.row-end-3.grid.grid-rows-subgrid.p-2.shadow-xl.bg-white.rounded-2xl.transition-transform
                        ."hover:scale-110" href=(NewUserEmployeeRoute)
                        {
                            div.p-10.bg-primary-default.text-center.text-3xl.font-bold.text-white.rounded-2xl.shadow-xl {"Pegawai"}
                            div {
                                p {
                                    "Anda adalah pegawai Rumah Sakit Umum Gladish Medical Center yang sudah mendapatkan Kode Pegawai"
                                }
                            }
                        }
                        a.row-start-1.row-end-3.grid.grid-rows-subgrid.p-2.shadow-xl.bg-white.rounded-2xl.transition-transform
                        ."hover:scale-110" href="#"
                        {
                            div.p-10.bg-primary-default.text-center.text-3xl.font-bold.text-white.rounded-2xl.shadow-xl {"Pasien"}
                            div {
                                p {
                                    "Anda adalah pasien yang sudah melakukan registrasi di Rumah Sakit Umum Gladish Medical Center"
                                }
                            }
                        }
                        a.row-start-1.row-end-3.grid.grid-rows-subgrid.p-2.shadow-xl.bg-white.rounded-2xl.transition-transform
                        ."hover:scale-110" href="#" {
                            div.p-10.bg-primary-default.text-center.text-3xl.font-bold.text-white.rounded-2xl.shadow-xl {"Pasien Baru"}
                            div {
                                p {
                                    "Anda adalah pasien yang belum pernah berobat di RSU Gladish Medical Center"
                                }
                            }
                        }
                    }
                }
            }
        },
        (),
    )
}
