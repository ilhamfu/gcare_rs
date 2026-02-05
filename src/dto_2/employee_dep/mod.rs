mod base;
mod with_supervisor;
pub use base::*;
pub use with_supervisor::*;

use super::{PersonSex, PgAsFilter};

pub mod tables {
    pub const TABLE_NAME: &str = "employee_dep";
    pub const CODE: &str = "code";
    pub const DEPARTMENT_ID: &str = "department_id";
    pub const DEPARTMENT_NAME: &str = "department_name";
    pub const DEPARTMENT_CODE: &str = "department_code";
    pub const PERSON_ID: &str = "person_id";
    pub const CREATED_AT: &str = "created_at";
    pub const UPDATED_AT: &str = "updated_at";
    pub const SEX: &str = "sex";
    pub const NAME: &str = "name";
    pub const SUPERVISOR_ID: &str = "supervisor_id";
}

pub enum EmployeeDepFilter {
    Id(i32),
    Department(Option<i32>),
    Supervisor(i32),
    NameLike(String),
    IdNotAny(Vec<i32>),
    IdAny(Vec<i32>),
    Gender(Option<PersonSex>),
}

impl PgAsFilter for EmployeeDepFilter {
    fn to_filter(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {
        match self {
            EmployeeDepFilter::Supervisor(id) => {
                qb.push(" and emp.supervisor_id = ").push_bind(id);
            }
            EmployeeDepFilter::Id(id) => {
                qb.push(" and emp.person_id = ").push_bind(id);
            }
            EmployeeDepFilter::Department(Some(id)) => {
                qb.push(" and emp.department_id = ").push_bind(id);
            }
            EmployeeDepFilter::NameLike(ref name) => {
                qb.push(" and emp.name ilike ")
                    .push_bind(format!("%{name}%"));
            }
            EmployeeDepFilter::IdAny(ids) => {
                qb.push(" and emp.person_id = ANY(")
                    .push_bind(ids)
                    .push(")");
            }
            EmployeeDepFilter::IdNotAny(ids) => {
                qb.push(" and emp.person_id <> ALL(")
                    .push_bind(ids)
                    .push(")");
            }
            _ => {}
        }
    }
}

pub enum EmployeeDepOrder {
    None,
    NameAsc,
    NameDesc,
}

impl EmployeeDepOrder {
    pub fn to_order(self, qb: &mut sqlx::QueryBuilder<sqlx::Postgres>) {
        match self {
            EmployeeDepOrder::NameAsc => {
                qb.push(" order by emp.name asc");
            }
            EmployeeDepOrder::NameDesc => {
                qb.push(" order by emp.name desc");
            }
            _ => {}
        }
    }
}
