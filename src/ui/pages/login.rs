use maud::{html, Markup};

use crate::ui::components::{
    button::Button,
    input::{Input, Password},
    input_wrapper::InputWrapper,
};

use crate::ui::templates::BaseTemplate;

pub fn create_login_page(template: &BaseTemplate, csrf: &str) -> Markup {
    template.auth_template().render(
        "Login | GCare",
        html! {
            h2.mt-20.mb-14.text-3xl.font-bold.text-secondary-default{"Login"}
            form.flex.flex-col.mt-5 hx-boost="true" method="POST" {
                input type="hidden" name="_token" value=(csrf);
                (
                    InputWrapper::md()
                    .label_for("credential")
                    .render(Input::md().id("credential")
                        .placeholder("Username / Email")
                        .name("credential")
                        .render(None,None))
                )
                (
                    InputWrapper::md()
                    .label_for("password")
                    .render(Password::md()
                        .id("password")
                        .name("password")
                        .placeholder("Password")
                        .render(None))
                )
                (
                    Button::lg()
                        .button_type("submit")
                        .render("Login", None)
                )
                .flex.item-end.mt-2 {
                    a .text-secondary-default.font-bold."hover:underline" href="/register" {"Daftar Akun Baru"}
                }
            }
        },
        (),
    )
}
