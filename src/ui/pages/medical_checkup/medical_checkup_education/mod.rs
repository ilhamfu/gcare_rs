mod education;
mod initial_study;

pub use education::*;
pub use initial_study::*;
use maud::{html, Markup};

use crate::{
    dto::{MedicalCheckupWithPatien, UserForSession},
    server::route::{EducationCollectionRoute, InitialStudyRoute},
    ui::{components::subsidebar_link::create_subsidebar, templates::BaseTemplate, Postbody},
};

pub fn create_medical_checkup_education_layout(
    template: &BaseTemplate,
    mc: &MedicalCheckupWithPatien,
    user: &Option<UserForSession>,
    active: usize,
    body: Markup,
    preend: impl Into<Postbody>,
) -> Markup {
    let education_collection_route = EducationCollectionRoute {
        medical_checkup: mc.code.to_owned(),
    };
    let subsidebar = [
        (
            InitialStudyRoute {
                medical_checkup: mc.code.to_owned(),
            }
            .to_string(),
            "Kajian Awal",
            active == 0,
        ),
        (
            EducationCollectionRoute {
                medical_checkup: mc.code.to_owned(),
            }
            .to_string(),
            "Data",
            active == 1,
        ),
        (
            education_collection_route.to_string(),
            "Template",
            active == 2,
        ),
    ];
    let body = html! {
        div class="grid grid-cols-[196px,1fr] grid-rows-1 h-full"{
            (create_subsidebar(&subsidebar))
            (body)
        }
    };
    template.medical_checkup(user, mc).set_active(1).render(
        &format!("Edukasi - {} | GCare", mc.code),
        body,
        preend,
    )
}
