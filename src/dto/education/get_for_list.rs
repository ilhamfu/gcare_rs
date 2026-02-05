use sqlx::PgConnection;

use crate::{
    dto::{Department, Employee, EmployeeWithDepartment, Person, PrefixedFromRow},
    server::RouteResult,
};

use super::Education;

pub struct EducationDetail {
    education: Education,
    pub verified_by: Option<EmployeeWithDepartment>,
    pub educator: EmployeeWithDepartment,
}

impl std::ops::Deref for EducationDetail {
    type Target = Education;
    fn deref(&self) -> &Self::Target {
        &self.education
    }
}

pub struct GetAllEducationFilter {
    pub verified: Option<bool>,
    pub medical_checkup_id: i32,
}

pub async fn get_all_education(
    conn: &mut PgConnection,
    filter: GetAllEducationFilter,
) -> RouteResult<Vec<EducationDetail>> {
    let mut q = sqlx::QueryBuilder::new(
        r#"select
            edu.id as education__id,
            edu.taken_at as education__taken_at,
            edu.medical_checkup_id as education__medical_checkup_id,
            edu.educator_id as education__educator_id,
            edu.recipient_patient as education__recipient_patient,
            edu.recipient_relation as education__recipient_relation,
            edu.recipient_other_relation as education__recipient_other_relation,
            edu.recipient_name as education__recipient_name,
            edu.method as education__method,
            edu.other_method as education__other_method,
            edu.topic as education__topic,
            edu.description as education__description,
            edu.media as education__media,
            edu.other_media as education__other_media,
            edu.media_code as education__media_code,
            edu.difficulty as education__difficulty,
            edu.requirement as education__requirement,
            edu.verified_by_id as education__verified_by_id,
            edu.verified_at as education__verified_at,
            edu.signature_media_id as education__signature_media_id,

            edu_emp.person_id as educator__person_id,
            edu_emp.code as educator__code,
            edu_emp.department_id as educator__department_id,
            edu_emp.supervisor_id as educator__supervisor_id,
            edu_emp.created_at as educator__created_at,
            edu_emp.updated_at as educator__updated_at,

            edu_dep.id as educator__department__id,
            edu_dep.code as educator__department__code,
            edu_dep.name as educator__department__name,

            edu_psn.id as educator__person__id,
            edu_psn.identity_number as educator__person__identity_number,
            edu_psn.name as educator__person__name,
            edu_psn.sex as educator__person__sex,
            edu_psn.birthdate as educator__person__birthdate,
            edu_psn.created_at as educator__person__created_at,
            edu_psn.updated_at as educator__person__updated_at,

            ver_emp.person_id as verified_by__person_id,
            ver_emp.code as verified_by__code,
            ver_emp.department_id as verified_by__department_id,
            ver_emp.supervisor_id as verified_by__supervisor_id,
            ver_emp.created_at as verified_by__created_at,
            ver_emp.updated_at as verified_by__updated_at,

            ver_dep.id as verified_by__department__id,
            ver_dep.code as verified_by__department__code,
            ver_dep.name as verified_by__department__name,

            ver_psn.id as verified_by__person__id,
            ver_psn.identity_number as verified_by__person__identity_number,
            ver_psn.name as verified_by__person__name,
            ver_psn.sex as verified_by__person__sex,
            ver_psn.birthdate as verified_by__person__birthdate,
            ver_psn.created_at as verified_by__person__created_at,
            ver_psn.updated_at as verified_by__person__updated_at
        from mc_education edu
        inner join employee edu_emp on edu_emp.person_id = edu.educator_id 
        inner join department edu_dep on edu_dep.id = edu_emp.department_id
        inner join person edu_psn on edu_psn.id = edu_emp.person_id
        left join employee ver_emp on ver_emp.person_id = edu.verified_by_id
        left join department ver_dep on ver_dep.id = ver_emp.department_id 
        left join person ver_psn on ver_psn.id = ver_emp.person_id
        where 1 = 1
    "#,
    );

    q.push(" and edu.medical_checkup_id = ")
        .push_bind(filter.medical_checkup_id);

    match filter.verified {
        Some(true) => {
            q.push(" and edu.verified_by_id is not null ");
        }
        Some(false) => {
            q.push(" and edu.verified_by_id is null ");
        }
        _ => {}
    }

    Ok(q.build()
        .try_map(|row| {
            let education = Education::from_row_prefix(&row, "education")?;
            Ok(EducationDetail {
                verified_by: if education.verified_by_id.is_some() {
                    Some(EmployeeWithDepartment {
                        employee: Employee::from_row_prefix(&row, "verified_by")?,
                        person: Person::from_row_prefix(&row, "verified_by__person")?,
                        department: Department::from_row_prefix(&row, "verified_by__department")?,
                    })
                } else {
                    None
                },
                educator: EmployeeWithDepartment {
                    employee: Employee::from_row_prefix(&row, "educator")?,
                    person: Person::from_row_prefix(&row, "educator__person")?,
                    department: Department::from_row_prefix(&row, "educator__department")?,
                },
                education,
            })
        })
        .fetch_all(conn)
        .await?)
}
