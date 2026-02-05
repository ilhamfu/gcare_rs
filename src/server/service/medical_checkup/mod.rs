pub mod collection;
pub mod detail;

pub mod education;
pub mod initial_study;

use sqlx::Acquire;
use tracing::trace;

use crate::{
    dto::{
        create_medical_checkup, create_patient, create_person,
        get_medical_checkup_with_patient_by_code, get_medical_checkup_with_patient_by_id,
        get_patient_by_code, get_person_by_identity_number,
        is_initial_study_with_medical_checkup_id_is_exists, CreateMedicalCheckup,
        CreatePatientInput, CreatePersonInput, MedicalCheckupWithPatien,
    },
    server::{state::AppRepo, RouteResult},
    util::SqlxResultExtension,
};

pub async fn get_medical_checkup(
    state: &AppRepo,
    mc: &str,
) -> Result<Option<MedicalCheckupWithPatien>, sqlx::Error> {
    trace!("Searching medical checkup with code `{mc}` in main database");

    let mut conn = state.pool.acquire().await?;

    if let Some(medical_checkup) = get_medical_checkup_with_patient_by_code(&mut conn, mc).await? {
        trace!("Medical checkup with code `{mc}` is found in main database");
        return Ok(Some(medical_checkup));
    }

    let mut trans = conn.begin().await?;

    trace!("Medical checkup with code `{mc}` is not found in main database");
    let Some(ref khanza) = state.khanza else {
        trace!("Khanza is not connected, skippping khanza");
        return Ok(None);
    };

    trace!("Searching Medical checkup with code `{mc}` in khanza database");
    let Some(khanza_medical_checkup) = khanza
        .get_medical_checkup_by_id(mc)
        .await
        .opt_if_not_found()?
    else {
        trace!("Medical checkup with code `{mc}` is not found in khanza database");
        return Ok(None);
    };

    trace!("Medical checkup with code `{mc}` is found in khanza database");
    trace!(
        "Check if Patient with code `{}` is mapped to main database",
        khanza_medical_checkup.patient_code
    );
    let patient = if let Some(item) =
        get_patient_by_code(&mut trans, &khanza_medical_checkup.patient_code).await?
    {
        trace!(
            "Patient with code `{}` is mapped to main database",
            khanza_medical_checkup.patient_code
        );
        item.person_id
    } else {
        trace!(
            "Patient with code `{}` is not mapped to main database, begin mapping Patient",
            khanza_medical_checkup.patient_code
        );
        let Some(khanza_patient) = khanza
            .get_patient_by_code(&khanza_medical_checkup.patient_code)
            .await
            .opt_if_not_found()?
        else {
            trace!(
                "Patient with code `{}` is not exist in khanza database for some reason",
                khanza_medical_checkup.patient_code
            );
            return Ok(None);
        };

        trace!(
            "Check if Person with identity number `{}` is exists in main database",
            khanza_patient.identity_number
        );
        let person = if let Some(item) =
            get_person_by_identity_number(&mut trans, &khanza_patient.identity_number).await?
        {
            trace!(
                "Person with identity number `{}` is exists in main database",
                khanza_patient.identity_number
            );
            item.id
        } else {
            trace!(
                "Person with identity number `{}` is not exists in main database, mapping Person record",
                khanza_patient.identity_number
            );
            create_person(
                &mut trans,
                CreatePersonInput {
                    identity_number: khanza_patient.identity_number.to_owned(),
                    name: khanza_patient.name.to_owned(),
                    sex: match khanza_patient.sex {
                        gcare_khanza::KhanzaSex::Male => crate::dto::PersonSex::Male,
                        gcare_khanza::KhanzaSex::Female => crate::dto::PersonSex::Female,
                    },
                    birthdate: khanza_patient.birthdate,
                    registered_at: chrono::Local::now(),
                },
            )
            .await?
        };

        trace!(
            "Mapping Person with identity number `{}` success, Created Person id `{}`, creating patient",
            khanza_patient.identity_number,
            person
        );

        create_patient(
            &mut trans,
            CreatePatientInput {
                person_id: person,
                registered_at: chrono::Local::now(),
                code: khanza_patient.code.to_owned(),
            },
        )
        .await?;

        trace!(
            "Mapping Patient with code `{}` success, Created Patient id `{}`",
            khanza_patient.code,
            person
        );

        person
    };

    let created = create_medical_checkup(
        &mut trans,
        CreateMedicalCheckup {
            code: khanza_medical_checkup.code.to_string(),
            patient_id: patient,
            registered_at: khanza_medical_checkup.registrated_at,
        },
    )
    .await?;

    trace!("Mapping medical checkup success");

    trans.commit().await?;

    trace!("Committing transaction success");

    let crt = get_medical_checkup_with_patient_by_id(&mut conn, created).await?;

    Ok(crt)
}

pub async fn is_initial_study_exist(state: &AppRepo, med_check_id: i32) -> RouteResult<bool> {
    let mut conn = state.pool.acquire().await?;
    Ok(is_initial_study_with_medical_checkup_id_is_exists(&mut conn, med_check_id).await?)
}
