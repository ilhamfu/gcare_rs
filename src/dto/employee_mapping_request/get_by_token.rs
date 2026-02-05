use sqlx::PgConnection;

use super::{
    EmployeeMappingRequest, EmployeeMappingRequestFilter, EmployeeMappingRequestWithEmployeeAndUser,
};
use crate::dto::{EmployeeWithDepartment, PrefixedFromRow, User};

pub async fn get_employee_mapping_request_with_employee_and_user_by_token(
    conn: &mut PgConnection,
    token: &str,
    filter: Option<EmployeeMappingRequestFilter>,
) -> sqlx::Result<Option<EmployeeMappingRequestWithEmployeeAndUser>> {
    let mut qb = sqlx::QueryBuilder::new(
        "select
            rme.request_token as rme__request_token,
            rme.user_id as rme__user_id,
            rme.employee_id as rme__employee_id,
            rme.requested_at as rme__requested_at,
            rme.accepted as rme__accepted,
            rme.validated_at as rme__validated_at,
            rme.validated_by_id as rme__validated_by_id,
            rme__usr.id as user__id,
            rme__usr.username as user__username,
            rme__usr.email as user__email,
            rme__usr.created_at as user__created_at,
            rme__usr.updated_at as user__updated_at,
            rme__usr.person_id as user__person_id,
            rme__emp.person_id as employee__person_id,
            rme__emp.code as employee__code,
            rme__emp.supervisor_id as employee__supervisor_id,
            rme__emp.created_at as employee__created_at,
            rme__emp.updated_at as employee__updated_at,
            rme__emp__dep.id as department__id,
            rme__emp__dep.code as department__code,
            rme__emp__dep.name as department__name,
            rme__emp__psn.id as person__id,
            rme__emp__psn.name as person__name,
            rme__emp__psn.identity_number as person__identity_number,
            rme__emp__psn.sex as person__sex,
            rme__emp__psn.birthdate as person__birthdate
        from employee_mapping_request rme 
        inner join users rme__usr on rme__usr.id = rme.user_id 
        inner join employee rme__emp on rme__emp.person_id = rme.employee_id 
        inner join person rme__emp__psn on rme__emp__psn.id = rme__emp.person_id
        inner join department rme__emp__dep on rme__emp__dep.id = rme__emp.department_id
        where rme.request_token = ",
    );

    qb.push_bind(token);

    if let Some((validated, accepted)) = filter.as_ref().and_then(|item| item.validated) {
        qb.push(" and rme.validated_at is ")
            .push(if validated { "not null" } else { "null" });

        if let Some(acc) = accepted {
            qb.push(" and ").push(if acc {
                "not rme.accepted"
            } else {
                "rme.accepted"
            });
        }
    }

    qb.build()
        .try_map(|row| {
            Ok(EmployeeMappingRequestWithEmployeeAndUser {
                request: PrefixedFromRow::from_row_prefix(&row, "rme")?,
                user: User::from_row_prefix(&row, "user")?,
                employee: EmployeeWithDepartment {
                    employee: PrefixedFromRow::from_row_prefix(&row, "employee")?,
                    person: PrefixedFromRow::from_row_prefix(&row, "person")?,
                    department: PrefixedFromRow::from_row_prefix(&row, "department")?,
                },
            })
        })
        .fetch_optional(conn)
        .await
}

pub async fn get_employee_mapping_request_by_token(
    conn: &mut PgConnection,
    token: &str,
    filter: Option<EmployeeMappingRequestFilter>,
) -> sqlx::Result<Option<EmployeeMappingRequest>> {
    let mut qb = sqlx::QueryBuilder::new(
        "select
            rme.request_token as rme__request_token,
            rme.user_id as rme__user_id,
            rme.employee_id as rme__employee_id,
            rme.requested_at as rme__requested_at,
            rme.accepted as rme__accepted,
            rme.validated_at as rme__validated_at,
            rme.validated_by_id as rme__validated_by_id
        from employee_mapping_request rme 
        where rme.request_token = ",
    );

    qb.push_bind(token);

    if let Some((validated, accepted)) = filter.as_ref().and_then(|item| item.validated) {
        qb.push(" and rme.validated_at is ")
            .push(if validated { "not null" } else { "null" });

        if let Some(acc) = accepted {
            qb.push(" and ").push(if acc {
                "not rme.accepted"
            } else {
                "rme.accepted"
            });
        }
    }

    qb.build()
        .try_map(|row| PrefixedFromRow::from_row_prefix(&row, "rme"))
        .fetch_optional(conn)
        .await
}
