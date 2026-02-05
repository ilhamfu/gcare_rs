use maud::{html, PreEscaped, Render};

use crate::{
    server::route::UploadRoute,
    ui::{components::button::Button, ExtraRender},
};

static SCRIPT: &str = r##"
    behavior SignaturePadBh(pad)
        init 
            js(me,pad)
                let spad = new SignaturePad(pad);
                spad.addEventListener("endStroke",()=>{
                    pad.toBlob((val)=>{
                        me.dispatchEvent(new CustomEvent("updatedSignature",{detail:{signature_blob:val}}));
                    })
                });
                return {
                    clear(){spad.clear()},
                }
            end set :spad to it
        on updatedSignature(signature_blob) remove @disabled from #signature-submit then set :signature to signature_blob
        on click from #cancel-signature call my close()
        on click from #clear-signature or close call :spad's clear() then add @disabled to #signature-submit
        on htmx:configRequest(parameters) call parameters's append("file",:signature,"signature.png")
        on htmx:afterRequest call my close()
    end
"##;

pub struct SignatureDialog<'a> {
    target: &'a str,
    swap_strategy: &'a str,
    upload_url: &'a str,
}

impl<'a> SignatureDialog<'a> {
    pub fn new(target: &'a str, swap_strategy: &'a str, upload_url: &'a str) -> Self {
        Self {
            target,
            swap_strategy,
            upload_url,
        }
    }
}

impl<'a> ExtraRender for SignatureDialog<'a> {
    const RENDER_NAME: &'static str = "signature-dialog";
}

impl<'a> Render for SignatureDialog<'a> {
    fn render(&self) -> maud::Markup {
        html! {
            script type="text/hyperscript" {(PreEscaped(SCRIPT))}
            dialog.rounded-lg #signature-dialog
                "_"="install SignaturePadBh(pad:#signature-canvas)"{
                .px-3.py-2.flex.flex-col.items-center {
                    canvas #signature-canvas width="1024" height="512" class="border border-dashed border-gray-400 rounded lg" {}
                    .mt-4.grid.grid-cols-4.gap-x-3.self-stretch{
                        form.col-span-2.grid.grid-cols-1.grid-rows-1
                            method="post"
                            enctype="multipart/form-data"
                            hx-post=(UploadRoute{upload_url:self.upload_url.to_owned()}) // TODO : Upload signature route
                            hx-swap=(self.swap_strategy)
                            hx-target=(self.target)
                            hx-trigger="submit"
                        {
                            (Button::md().disabled(true).id("signature-submit").button_type("submit").render("Gunakan Tanda Tangan", None))
                        }
                        (Button::md().outline().id("clear-signature").button_type("submit").render("Bersihkan", None))
                        (Button::md().outline().id("cancel-signature").button_type("submit").render("Batal", None))
                    }
                }
            }

        }
    }
}
