use sqlx::PgConnection;

use crate::dto::{try_get_prefix, Department, Person, PrefixedFromRow, UtcDateTime};

#[derive(Debug)]
pub struct Employee {
    pub person_id: i32,
    pub code: String,
    pub supervisor_id: Option<i32>,

    pub created_at: UtcDateTime,
    pub updated_at: UtcDateTime,
}

pub struct EmployeeWithDepartment {
    pub(in crate::dto) employee: Employee,
    pub person: Person,
    pub department: Department,
}

impl std::ops::Deref for EmployeeWithDepartment {
    type Target = Employee;
    fn deref(&self) -> &Self::Target {
        &self.employee
    }
}

impl PrefixedFromRow for Employee {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            person_id: try_get_prefix(row, prefix, "person_id")?,
            code: try_get_prefix(row, prefix, "code")?,
            supervisor_id: try_get_prefix(row, prefix, "supervisor_id")?,
            created_at: try_get_prefix(row, prefix, "created_at")?,
            updated_at: try_get_prefix(row, prefix, "updated_at")?,
        })
    }
}

pub async fn get_employee_with_department_by_id(
    conn: &mut PgConnection,
    id: i32,
) -> sqlx::Result<Option<EmployeeWithDepartment>> {
    sqlx::query(
        "select
            emp.person_id as employee__person_id,
            emp.code as employee__code,
            emp.supervisor_id as employee__supervisor_id,
            emp.created_at as employee__created_at,
            emp.updated_at as employee__updated_at,
            dep.id as department__id,
            dep.code as department__code,
            dep.name as department__name,
            psn.id as person__id,
            psn.name as person__name,
            psn.identity_number as person__identity_number,
            psn.sex as person__sex,
            psn.birthdate as person__birthdate
        from employee emp
        inner join department dep on dep.id = emp.department_id 
        inner join person psn on psn.id = emp.person_id
        where emp.person_id = $1",
    )
    .bind(id)
    .try_map(|row| {
        Ok(EmployeeWithDepartment {
            employee: PrefixedFromRow::from_row_prefix(&row, "employee")?,
            person: PrefixedFromRow::from_row_prefix(&row, "person")?,
            department: PrefixedFromRow::from_row_prefix(&row, "department")?,
        })
    })
    .fetch_optional(conn)
    .await
}

pub struct GetAllWithDepartmentFilter {
    pub department_id: Option<i32>,
    pub name_like: Option<String>,
    pub id_not_any: Option<Vec<i32>>,
    pub id_any: Option<Vec<i32>>,
    pub mapped_to_user: Option<bool>,
}

pub async fn get_employees_with_department(
    conn: &mut PgConnection,
    filter: GetAllWithDepartmentFilter,
    limit: i32,
    offset: i32,
) -> sqlx::Result<Vec<EmployeeWithDepartment>> {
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
                emp_psn.birthdate as employee_person__birthdate
            from employee emp
            inner join department emp_dep on emp_dep.id = emp.department_id 
            inner join person emp_psn on emp_psn.id = emp.person_id
            where 1 = 1",
    );

    if let Some(fil) = filter.department_id {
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

    match filter.mapped_to_user {
        Some(true) => {
            qb.push(
                " and emp.person_id in (select person_id from users where person_id is not null)",
            );
        }
        Some(false) => {
            qb.push(" and emp.person_id in (select person_id from users where person_id is null)");
        }
        None => {}
    }

    if limit > 0 {
        qb.push(" limit ").push_bind(limit);
    }

    qb.build()
        .try_map(|row| {
            Ok(EmployeeWithDepartment {
                employee: Employee::from_row_prefix(&row, "employee")?,
                person: Person::from_row_prefix(&row, "employee_person")?,
                department: Department::from_row_prefix(&row, "employee_department")?,
            })
        })
        .fetch_all(conn)
        .await
}
