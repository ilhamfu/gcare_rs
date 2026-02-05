use crate::dto::{Department, Person, PrefixedFromRow};

use sqlx::{PgConnection, Row};

use super::{Employee, EmployeeWithDepartment, GetAllWithDepartmentFilter};
pub struct EmployeeWithDepartmentAndSupervisor {
    pub employee: EmployeeWithDepartment,
    pub supervisor: Option<EmployeeWithDepartment>,
}

impl std::ops::Deref for EmployeeWithDepartmentAndSupervisor {
    type Target = EmployeeWithDepartment;
    fn deref(&self) -> &Self::Target {
        &self.employee
    }
}
pub async fn get_employees_with_department_and_supervisor(
    conn: &mut PgConnection,
    filter: GetAllWithDepartmentFilter,
    _limit: i32,
    _offset: i32,
) -> sqlx::Result<Vec<EmployeeWithDepartmentAndSupervisor>> {
    let mut qb = sqlx::QueryBuilder::new(
        "select
            emp.person_id as employee__person_id,
            emp.code as employee__code,
            emp.supervisor_id as employee__supervisor_id,
            emp.created_at as employee__created_at,
            emp.updated_at as employee__updated_at,
            emp_dep.id as employee_department__id,
            emp_dep.code as employee_department__code,
            emp_dep.name as employee_department__name,
            emp_psn.id as employee_person__id,
            emp_psn.name as employee_person__name,
            emp_psn.identity_number as employee_person__identity_number,
            emp_psn.sex as employee_person__sex,
            emp_psn.birthdate as employee_person__birthdate,
            emp.person_id as employee__person_id,
            emp.code as employee__code,
            emp.supervisor_id as employee__supervisor_id,
            emp.created_at as employee__created_at,
            emp.updated_at as employee__updated_at,
            emp_dep.id as employee_department__id,
            emp_dep.code as employee_department__code,
            emp_dep.name as employee_department__name,
            emp_psn.id as employee_person__id,
            emp_psn.name as employee_person__name,
            emp_psn.identity_number as employee_person__identity_number,
            emp_psn.sex as employee_person__sex,
            emp_psn.birthdate as employee_person__birthdate,
            spv.person_id as supervisor__person_id,
            spv.code as supervisor__code,
            spv.supervisor_id as supervisor__supervisor_id,
            spv.created_at as supervisor__created_at,
            spv.updated_at as supervisor__updated_at,
            spv_dep.id as supervisor_department__id,
            spv_dep.code as supervisor_department__code,
            spv_dep.name as supervisor_department__name,
            spv_psn.id as supervisor_person__id,
            spv_psn.name as supervisor_person__name,
            spv_psn.identity_number as supervisor_person__identity_number,
            spv_psn.sex as supervisor_person__sex,
            spv_psn.birthdate as supervisor_person__birthdate,
            spv.person_id as supervisor__person_id,
            spv.code as supervisor__code,
            spv.supervisor_id as supervisor__supervisor_id,
            spv.created_at as supervisor__created_at,
            spv.updated_at as supervisor__updated_at,
            spv_dep.id as supervisor_department__id,
            spv_dep.code as supervisor_department__code,
            spv_dep.name as supervisor_department__name,
            spv_psn.id as supervisor_person__id,
            spv_psn.name as supervisor_person__name,
            spv_psn.identity_number as supervisor_person__identity_number,
            spv_psn.sex as supervisor_person__sex,
            spv_psn.birthdate as supervisor_person__birthdate
        from employee emp
        inner join department emp_dep on emp_dep.id = emp.department_id 
        inner join person emp_psn on emp_psn.id = emp.person_id
        left join employee spv on spv.person_id = emp.supervisor_id
        left join department spv_dep on spv_dep.id = spv.department_id 
        left join person spv_psn on spv_psn.id = spv.person_id
        where 1 = 1",
    );

    if let Some(fil) = filter
        .department_id
        .and_then(|tem| if tem > 0 { Some(tem) } else { None })
    {
        qb.push(" and emp.department_id = ").push_bind(fil);
    }
    if let Some(fil) = filter.name_like {
        qb.push(" and emp_psn.name ilike ")
            .push_bind(format!("%{fil}%"));
    }
    if let Some(fil) = filter.id_not_any {
        qb.push(" and emp.person_id <> ALL( ")
            .push_bind(fil)
            .push(")");
    }
    if let Some(fil) = filter.id_any {
        qb.push(" and emp.person_id = ANY( ")
            .push_bind(fil)
            .push(")");
    }

    qb.push(" order by emp_psn.name asc");

    qb.build()
        .try_map(|row| {
            Ok(EmployeeWithDepartmentAndSupervisor {
                employee: EmployeeWithDepartment {
                    employee: Employee::from_row_prefix(&row, "employee")?,
                    person: Person::from_row_prefix(&row, "employee_person")?,
                    department: Department::from_row_prefix(&row, "employee_department")?,
                },
                supervisor: row
                    .try_get::<Option<_>, _>("employee__supervisor_id")?
                    .map(|_: i32| {
                        Ok(EmployeeWithDepartment {
                            employee: Employee::from_row_prefix(&row, "supervisor")?,
                            person: Person::from_row_prefix(&row, "supervisor_person")?,
                            department: Department::from_row_prefix(&row, "supervisor_department")?,
                        }) as sqlx::Result<_>
                    })
                    .transpose()?,
            })
        })
        .fetch_all(conn)
        .await
}

pub struct GetEmployeeWithDepartmentAndSupervisorFilter {
    pub mapped_to_user: Option<bool>,
}

pub async fn get_employee_with_department_and_supervisor_by_id(
    conn: &mut PgConnection,
    id: i32,
    extra_filter: Option<GetEmployeeWithDepartmentAndSupervisorFilter>,
) -> sqlx::Result<Option<EmployeeWithDepartmentAndSupervisor>> {
    let mut qb = sqlx::QueryBuilder::new(
        r#"select
                emp.person_id as employee__person_id,
                emp.code as employee__code,
                emp.supervisor_id as employee__supervisor_id,
                emp.created_at as employee__created_at,
                emp.updated_at as employee__updated_at,
                emp_dep.id as employee_department__id,
                emp_dep.code as employee_department__code,
                emp_dep.name as employee_department__name,
                emp_psn.id as employee_person__id,
                emp_psn.name as employee_person__name,
                emp_psn.identity_number as employee_person__identity_number,
                emp_psn.sex as employee_person__sex,
                emp_psn.birthdate as employee_person__birthdate,
                emp.person_id as employee__person_id,
                emp.code as employee__code,
                emp.supervisor_id as employee__supervisor_id,
                emp.created_at as employee__created_at,
                emp.updated_at as employee__updated_at,
                emp_dep.id as employee_department__id,
                emp_dep.code as employee_department__code,
                emp_dep.name as employee_department__name,
                emp_psn.id as employee_person__id,
                emp_psn.name as employee_person__name,
                emp_psn.identity_number as employee_person__identity_number,
                emp_psn.sex as employee_person__sex,
                emp_psn.birthdate as employee_person__birthdate,
                spv.person_id as supervisor__person_id,
                spv.code as supervisor__code,
                spv.supervisor_id as supervisor__supervisor_id,
                spv.created_at as supervisor__created_at,
                spv.updated_at as supervisor__updated_at,
                spv_dep.id as supervisor_department__id,
                spv_dep.code as supervisor_department__code,
                spv_dep.name as supervisor_department__name,
                spv_psn.id as supervisor_person__id,
                spv_psn.name as supervisor_person__name,
                spv_psn.identity_number as supervisor_person__identity_number,
                spv_psn.sex as supervisor_person__sex,
                spv_psn.birthdate as supervisor_person__birthdate,
                spv.person_id as supervisor__person_id,
                spv.code as supervisor__code,
                spv.supervisor_id as supervisor__supervisor_id,
                spv.created_at as supervisor__created_at,
                spv.updated_at as supervisor__updated_at,
                spv_dep.id as supervisor_department__id,
                spv_dep.code as supervisor_department__code,
                spv_dep.name as supervisor_department__name,
                spv_psn.id as supervisor_person__id,
                spv_psn.name as supervisor_person__name,
                spv_psn.identity_number as supervisor_person__identity_number,
                spv_psn.sex as supervisor_person__sex,
                spv_psn.birthdate as supervisor_person__birthdate
            from employee emp
            inner join department emp_dep on emp_dep.id = emp.department_id 
            inner join person emp_psn on emp_psn.id = emp.person_id
            left join employee spv on spv.person_id = emp.supervisor_id
            left join department spv_dep on spv_dep.id = spv.department_id 
            left join person spv_psn on spv_psn.id = spv.person_id
            where "#,
    );

    qb.push("emp.person_id = ").push_bind(id);

    if let Some(filter) = extra_filter {
        match filter.mapped_to_user {
            Some(true) => {
                qb.push(" AND EXISTS(select 1 from users where person_id = ")
                    .push_bind(id)
                    .push(")");
            }
            Some(false) => {
                qb.push(" AND NOT EXISTS(select 1 from users where person_id = ")
                    .push_bind(id)
                    .push(")");
            }
            None => {}
        }
    }

    qb.build()
        .try_map(|row| {
            Ok(EmployeeWithDepartmentAndSupervisor {
                employee: EmployeeWithDepartment {
                    employee: Employee::from_row_prefix(&row, "employee")?,
                    person: Person::from_row_prefix(&row, "employee_person")?,
                    department: Department::from_row_prefix(&row, "employee_department")?,
                },
                supervisor: row
                    .try_get::<Option<_>, _>("employee__supervisor_id")?
                    .map(|_: i32| {
                        Ok(EmployeeWithDepartment {
                            employee: Employee::from_row_prefix(&row, "supervisor")?,
                            person: Person::from_row_prefix(&row, "supervisor_person")?,
                            department: Department::from_row_prefix(&row, "supervisor_department")?,
                        }) as sqlx::Result<_>
                    })
                    .transpose()?,
            })
        })
        .fetch_optional(conn)
        .await
}
