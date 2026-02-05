use axum::http::Uri;
use axum_extra::routing::TypedPath;

macro_rules! routes {
    ($route_struct:ident, $path:literal, ($($param:ident:$param_type:ty),*)) => {
        #[derive(Debug, axum_extra::routing::TypedPath,serde::Deserialize)]
        #[typed_path($path)]
        pub struct $route_struct{
            pub $($param:$param_type),*
        }
    };
    ($route_struct:ident, $path:literal) => {
        #[derive(Debug, axum_extra::routing::TypedPath)]
        #[typed_path($path)]
        pub struct $route_struct;
    };
}

routes!(DashboardRoute, "/");
routes!(LoginRoute, "/login");
routes!(LogoutRoute, "/logout");
routes!(RegisterRoute, "/register");
routes!(RegisterDeviceRoute, "/register-device");

// Medical Checkup {{{
routes!(MedicalCheckupCollectionRoute, "/perawatan");
routes!(MedicalCheckupDetailRoute, "/perawatan/:medical_checkup",(medical_checkup:String));
// Medical Checkup - Initial Study {{{
routes!(InitialStudyRoute, "/perawatan/:medical_checkup/kajian-awal",(medical_checkup:String));
routes!(InitialStudyCreateRoute, "/perawatan/:medical_checkup/kajian-awal/tambah",(medical_checkup:String));
// }}}
// Medical Checkup - Education {{{
routes!(EducationCollectionRoute, "/perawatan/:medical_checkup/edukasi",(medical_checkup:String));
routes!(EducationCreateRoute, "/perawatan/:medical_checkup/edukasi/tambah",(medical_checkup:String));
routes!(EducationCreateManyRoute, "/perawatan/:medical_checkup/edukasi/tambah-rutin",(medical_checkup:String));
routes!(EducationVerifyRoute, "/perawatan/:medical_checkup/edukasi/verifikasi",(medical_checkup:String));
routes!(EducationDeleteRoute, "/edukasi/:education/hapus",(education:i32));
routes!(EducationTemplateCreateRoute, "/template-edukasi/tambah");
// }}}
// }}}
routes!(NewUserRoute, "/user-baru");
routes!(NewUserEmployeeRoute, "/user-baru/pegawai");
routes!(
    NewUserEmployeeSelectedEmployeePartialRoute,
    "/_partial/new-user-employee/selected"
);

routes!(ValidateEmployeeMappingRequestRoute, "/pegawai/validasi");

routes!(JsonEmployeeListRoute, "/kepegawaian/_json/pegawai");

routes!(EmployeeListRoute, "/kepegawaian/pegawai");
routes!(EmployeeDetailRoute, "/kepegawaian/pegawai/:employee_id",(employee_id:i32));
routes!(EmployeeUpdateDepartmentRoute, "/kepegawaian/pegawai/:employee_id/update-departemen",(employee_id:i32));
routes!(EmployeeUpdateSupervisorRoute, "/kepegawaian/pegawai/:employee_id/update-supervisor",(employee_id:i32));
routes!(EmployeeScheduleRoute, "/kepegawaian/pegawai/:employee_id/jadwal",(employee_id:i32));
routes!(EmployeeMappingRequestRoute, "/kepegawaian/pegawai/pemetaan");
routes!(
    EmployeeMappingRequestAcceptRoute,
    "/kepegawaian/pegawai/pemetaan/:id/terima",(id:i32)
);
routes!(
    EmployeeMappingRequestRejectRoute,
    "/kepegawaian/pegawai/pemetaan/:id/tolak",(id:i32)
);
routes!(DepartmentListRoute, "/kepegawaian/departemen");

routes!(
    UsernameIsNotExistsValidationRoute,
    "/_validate/username-is-not-exists"
);
routes!(
    EmailIsNotExistsValidationRoute,
    "/_validate/email-is-not-exists"
);

routes!(UploadRoute, "/upload/:upload_url",(upload_url:String));
routes!(
    PartialCreateEducationByTemplateFormRoute,
    "/_partial/create-education-by-template-form"
);
routes!(PartialEmployeeListRoute, "/_partial/employee-list");
routes!(PartialDepartmentListRoute, "/_partial/department-list");
routes!(
    PartialEducationTemplateListRoute,
    "/_partial/education-template"
);
routes!(
    PartialEducationTemplateGetRoute,
    "/_partial/education-template/:education_id",
    (education_id:i32)
);

pub trait AxumToRoute: Sized {
    fn to_route(route: impl TypedPath) -> Self {
        Self::to_route_with_previous_uri(route, None)
    }
    fn to_route_with_previous_uri(route: impl TypedPath, prev: Option<&Uri>) -> Self;
}

#[derive(serde::Serialize)]
pub struct UnkFrom {
    from: String,
}

impl AxumToRoute for axum::response::Redirect {
    fn to_route_with_previous_uri(route: impl TypedPath, prev: Option<&Uri>) -> Self {
        let to = match prev {
            Some(val) => route
                .with_query_params(UnkFrom {
                    from: val.to_string(),
                })
                .to_string(),
            None => route.to_string(),
        };

        Self::to(&to)
    }
}
