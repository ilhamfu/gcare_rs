use sqlx::PgConnection;

use crate::dto::{
    try_get_prefix, Department, Employee, EmployeeWithDepartment, Person, PrefixedFromRow, User,
};

use super::EmployeeMappingRequest;

pub struct EmployeeMappingRequestWithUserAndEmployee {
    pub(in crate::dto) request: EmployeeMappingRequest,
    pub employee: EmployeeWithDepartment,
    pub user: User,
    pub verified_by: Option<User>,
}

impl std::ops::Deref for EmployeeMappingRequestWithUserAndEmployee {
    type Target = EmployeeMappingRequest;
    fn deref(&self) -> &Self::Target {
        &self.request
    }
}

pub struct EmployeeMappingRequestFilter {
    pub token: Option<String>,
    pub status: Option<EmployeeMappingRequestFilterStatus>,
}

pub enum EmployeeMappingRequestFilterStatus {
    Accepted,
    Rejected,
    NeedVerified,
}

pub async fn get_all_employee_mapping_request(
    conn: &mut PgConnection,
    filter: Option<EmployeeMappingRequestFilter>,
    limit: i32,
    offset: i32,
) -> sqlx::Result<Vec<EmployeeMappingRequestWithUserAndEmployee>> {
    let mut qb = sqlx::QueryBuilder::new(
        "select 
            emr.user_id as emr__user_id,
            emr.employee_id as emr__employee_id,
            emr.requested_at as emr__requested_at,
            emr.request_token as emr__request_token,
            emr.accepted as emr__accepted,
            emr.validated_at as emr__validated_at,
            emr.validated_by_id as emr__validated_by_id,
            emr_emp.person_id as emr_emp__person_id,
            emr_emp.code as emr_emp__code,
            emr_emp.department_id as emr_emp__department_id,
            emr_emp.supervisor_id as emr_emp__supervisor_id,
            emr_emp.created_at as emr_emp__created_at,
            emr_emp.updated_at as emr_emp__updated_at,
            emr_emp_dep.id as emr_emp_dep__id,
            emr_emp_dep.code as emr_emp_dep__code,
            emr_emp_dep.name as emr_emp_dep__name,
            emr_emp_psn.id as emr_emp_psn__id,
            emr_emp_psn.identity_number as emr_emp_psn__identity_number,
            emr_emp_psn.name as emr_emp_psn__name,
            emr_emp_psn.sex as emr_emp_psn__sex,
            emr_emp_psn.birthdate as emr_emp_psn__birthdate,
            emr_emp_psn.created_at as emr_emp_psn__created_at,
            emr_emp_psn.updated_at as emr_emp_psn__updated_at,
            emr_usr.id as emr_usr__id,
            emr_usr.username as emr_usr__username,
            emr_usr.email as emr_usr__email,
            emr_usr.hashed_password as emr_usr__hashed_password,
            emr_usr.new_user as emr_usr__new_user,
            emr_usr.created_at as emr_usr__created_at,
            emr_usr.updated_at as emr_usr__updated_at,
            emr_usr.person_id as emr_usr__person_id,
            emr_vld.id as emr_vld__id,
            emr_vld.username as emr_vld__username,
            emr_vld.email as emr_vld__email,
            emr_vld.hashed_password as emr_vld__hashed_password,
            emr_vld.new_user as emr_vld__new_user,
            emr_vld.created_at as emr_vld__created_at,
            emr_vld.updated_at as emr_vld__updated_at,
            emr_vld.person_id as emr_vld__person_id
        from employee_mapping_request emr 
        inner join employee emr_emp on emr_emp.person_id = emr.employee_id
        inner join department emr_emp_dep on emr_emp_dep.id = emr_emp.department_id
        inner join person emr_emp_psn on emr_emp_psn.id = emr_emp.person_id
        inner join users emr_usr on emr.user_id = emr_usr.id
        left join users emr_vld on emr_vld.id = emr.validated_by_id",
    );

    if let Some(filter) = filter {
        qb.push(" where 1=1");

        if let Some(val) = filter.token {
            qb.push(" and emr.request_token = ").push_bind(val);
        }

        if let Some(val) = filter.status {
            qb.push(" and");
            match val {
                EmployeeMappingRequestFilterStatus::Accepted => {
                    qb.push(" emr.accepted");
                }
                EmployeeMappingRequestFilterStatus::Rejected => {
                    qb.push(" not emr.accepted");
                }
                EmployeeMappingRequestFilterStatus::NeedVerified => {
                    qb.push(" emr.accepted is null");
                }
            }
        }
    }

    qb.push(" order by emr_emp_psn.name asc");

    qb.build()
        .try_map(|row| {
            Ok(EmployeeMappingRequestWithUserAndEmployee {
                request: EmployeeMappingRequest::from_row_prefix(&row, "emr")?,
                employee: EmployeeWithDepartment {
                    employee: Employee::from_row_prefix(&row, "emr_emp")?,
                    person: Person::from_row_prefix(&row, "emr_emp_psn")?,
                    department: Department::from_row_prefix(&row, "emr_emp_dep")?,
                },
                user: User::from_row_prefix(&row, "emr_usr")?,
                verified_by: try_get_prefix::<Option<i32>>(&row, "emr", "validated_by_id")?
                    .map(|_| User::from_row_prefix(&row, "emr_vld"))
                    .transpose()?,
            })
        })
        .fetch_all(conn)
        .await
}
