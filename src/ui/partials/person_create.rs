use maud::html;

use crate::ui::components::{
    input::{Input, Radio},
    input_wrapper::InputWrapper,
};

pub fn create_person_create_partial() -> maud::Markup {
    html! {
        .flex.flex-col.gap-y-6.pb-4{
            (InputWrapper::md()
                .label_for("identity-number")
                .label("No Ktp")
                .render(
                Input::md().id("identity-number").name("identity_number").render(None, None)
            ))
            (InputWrapper::md()
                .label_for("name")
                .label("Nama")
                .render(
                    Input::md().id("name").name("name").render(None, None)
            ))
            (InputWrapper::md()
                .label_for("sex-male")
                .label("Jenis Kelamin")
                .render(html!{
                    .flex.gap-x-8.py-3
                        "_"="on input or init if #education-acceptance-yes is the first <input[name=education_acceptance]:checked/> then add @disabled to #rejection-reason then set #rejection-reason's value to '' else remove @disabled from #rejection-reason"{
                        (Radio::new().name("sex").id("sex-male")
                            .value("male")
                            .label("Laki Laki")
                            .render(true))
                        (Radio::new().name("sex").id("sex-female")
                            .label("Perempuan")
                            .value("female")
                            .render(false))
                }}
            ))
            (InputWrapper::md()
                .label_for("birthdate")
                .label("Tanggal Lahir")
                .render(
                    Input::md()
                        .id("birthdate")
                        .name("birthdate")
                        .input_type("date")
                        .render(None, None)

            ))
        }
    }
}
