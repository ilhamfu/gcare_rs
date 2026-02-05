use maud::{html, PreEscaped, Render};

use crate::{
    dto::MedicalCheckupWithPatien,
    ui::{components::icons::EDUCATION_ICON, Postbody},
};

use super::dashboard_template::DashboardTemplate;

pub struct MedicalCheckupTemplate<'a> {
    template: DashboardTemplate<'a>,
    medical_checkup: &'a MedicalCheckupWithPatien,
    active: usize,
}

impl<'a> MedicalCheckupTemplate<'a> {
    pub fn new(
        template: DashboardTemplate<'a>,
        medical_checkup: &'a MedicalCheckupWithPatien,
        active_sidebar: usize,
    ) -> Self {
        Self {
            template,
            medical_checkup,
            active: active_sidebar,
        }
    }

    pub fn render(
        self,
        title: &'a str,
        body: impl Render,
        pre_end: impl Into<Postbody>,
    ) -> impl Render {
        // let subsidebar = [
        //     (
        //         InitialStudyRoute {
        //             medical_checkup: self.medical_checkup.code.to_owned(),
        //         }
        //         .to_string(),
        //         "Kajian Awal",
        //         self.active == 0,
        //     ),
        //     (
        //         EducationCollectionRoute {
        //             medical_checkup: self.medical_checkup.code.to_owned(),
        //         }
        //         .to_string(),
        //         "Data",
        //         self.active == 1,
        //     ),
        //     (
        //         EducationCollectionRoute {
        //             medical_checkup: self.medical_checkup.code.to_owned(),
        //         }
        //         .to_string(),
        //         "Template",
        //         self.active == 2,
        //     ),
        // ];
        // div class="grid grid-cols-[196px,1fr] grid-rows-1 h-full"{
        //     (create_subsidebar(&subsidebar))
        // }
        self.template
            .add_route((PreEscaped(EDUCATION_ICON), "".to_owned(), "Edukasi"))
            .set_active(self.active)
            .render(title, body, pre_end)
    }
}
