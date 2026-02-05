use axum::response::{IntoResponse, Redirect};
use axum_extra::extract::Query;

use crate::{
    dto::{get_all_education, GetAllEducationFilter},
    server::{
        route::{AxumToRoute, EducationCollectionRoute, InitialStudyCreateRoute},
        service::medical_checkup::{get_medical_checkup, is_initial_study_exist},
        util::{
            htmx::HtmxRequest,
            session::{StateWithSession, UserRole},
        },
        RouteResult,
    },
    ui::pages::{create_education_list_page, create_education_list_partial},
    util::OptionExtension,
};

#[derive(serde::Deserialize)]
pub struct EducationListQueryParam {
    #[serde(default = "default_verified_param")]
    verified: String,
}

pub fn default_verified_param() -> String {
    "all".to_owned()
}

pub async fn page(
    EducationCollectionRoute { medical_checkup }: EducationCollectionRoute,
    htmx: Option<HtmxRequest>,
    state: StateWithSession,
    Query(q): Query<EducationListQueryParam>,
) -> RouteResult<impl IntoResponse> {
    state.is_roles_or(UserRole::Employee)?;
    let med_check = get_medical_checkup(&state, &medical_checkup)
        .await?
        .some_or_not_found("Pemeriksaan tidak ditemukan")?;

    if !is_initial_study_exist(&state, med_check.id).await? {
        return Err(Redirect::to_route_with_previous_uri(
            InitialStudyCreateRoute {
                medical_checkup: med_check.code.to_owned(),
            },
            Some(&state.original_url),
        )
        .into());
    }

    let mut conn = state.pool.acquire().await?;
    let edus = get_all_education(
        &mut conn,
        GetAllEducationFilter {
            verified: match q.verified.as_str() {
                "yes" => Some(true),
                "no" => Some(false),
                _ => None,
            },
            medical_checkup_id: med_check.id,
        },
    )
    .await?;
    let list = &edus.iter().map(Into::into).collect::<Vec<_>>();

    Ok(match htmx {
        Some(HtmxRequest { boosted: true, .. }) | None => {
            create_education_list_page(&state.base_template, &med_check, &state.session.user, list)
        }
        _ => create_education_list_partial(list),
    })
}
