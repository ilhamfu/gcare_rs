use maud::{html, Markup};

use crate::{
    server::route::{EmailIsNotExistsValidationRoute, UsernameIsNotExistsValidationRoute},
    ui::components::{
        button::Button,
        input::{Input, Password},
        input_wrapper::InputWrapper,
    },
};

use crate::ui::templates::BaseTemplate;

pub fn create_register_page(template: &BaseTemplate, csrf: &str) -> Markup {
    template.auth_template().render(
        "Registrasi | GCare",
        html! {
            h2.mt-20.mb-14.text-3xl.font-bold.text-secondary-default{"Registrasi"}
            form.flex.flex-col.gap-y-1.mt-5 hx-boost="true" method="POST" 
                "_"="
                    init set :form_validation to {username:false,email:false,password:false} 
                    on validationError(detail)
                        add @disabled to #submit
                        set :form_validation[detail.name] to false
                    on validationOk(detail)
                        set :form_validation[detail.name] to true
                        if :form_validation.username and :form_validation.email and :form_validation.password then 
                            remove @disabled from #submit
                        end"
            {
                input type="hidden" name="_token" value=(csrf);
                div hx-post=(UsernameIsNotExistsValidationRoute) hx-params="username" hx-trigger="input delay:500ms"
                    hx-disable-elt="closest #username"
                    "_"="
                        on htmx:beforeRequest
                            get #username's checkValidity() if not it then 
                                send validationError(name:'username',message:'Username tidak valid')
                                halt
                            end
                        on validationError(detail) 
                            put detail.message into #username-error
                            add .invalid to #username
                        on validationOk(detail)
                            put '' into #username-error
                            remove .invalid from #username
                    "
                {
                    (
                        InputWrapper::md()
                        .label_for("username")
                        .render(Input::md().id("username")
                            .placeholder("Username")
                            .pattern("\\w{4,}")
                            .name("username")
                            .render(None,None))
                    )
                }

                div hx-post=(EmailIsNotExistsValidationRoute) hx-params="email" hx-trigger="input delay:501ms"
                    hx-disable-elt="closest #email"
                    "_"="
                        on htmx:beforeRequest
                            get #email's checkValidity() if not it then 
                                send validationError(name:'email',message:'Email tidak valid')
                                halt
                            end
                        on validationError(detail) 
                            put detail.message into #email-error
                            add .invalid to #email
                        on validationOk(detail) put '' into #email-error
                            remove .invalid from #email
                    "
                {
                    (
                        InputWrapper::md()
                        .label_for("email")
                        .render(Input::md()
                            .input_type("email")
                            .id("email")
                            .placeholder("Email")
                            .name("email")
                            .render(None,None))
                    )
                }
                .flex.flex-col.gap-y-1
                "_"=(r#"on input 
                        get #password's checkValidity() if not it then 
                            put "Password tidak valid" into #password-error 
                            put "" into #password-confirm-error
                            send validationError(name:"password")
                            exit
                        end
                        put "" into #password-error
                        if #password's value is not equal #password-confirm's value then
                            add .invalid to  #password-confirm
                            put "Password konfirmasi tidak sesuai" into #password-confirm-error
                            send validationError(name:"password")
                            exit
                        end
                        remove .invalid from #password-confirm
                        put "" into #password-confirm-error
                        send validationOk(name:"password")"#)
                    {
                    (
                        InputWrapper::md()
                        .label_for("password")
                        .render(Password::md()
                            .id("password")
                            .name("password")
                            .autocomplete("new-password")
                            .placeholder("Password")

                            .pattern("(?=.*\\d)(?=.*[a-z])(?=.*[A-Z]).{8,}")
                            .render(None))
                    )
                    (
                        InputWrapper::md()
                        .label_for("password-confirm")
                        .render(Password::md()
                            .id("password-confirm")
                            .name("password_confirm")
                            .autocomplete("new-password")
                            .placeholder("Konfirmasi Password")
                            .render(None))
                    )
                }
                (
                    Button::lg()
                        .id("submit")
                        .disabled(true)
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
