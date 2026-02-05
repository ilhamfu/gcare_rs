mod base;
mod create;

pub use base::*;
pub use create::*;

pub mod tables {
    pub const TABLE_NAME: &str = "employee";
    pub const CODE: &str = "code";
    pub const DEPARTMENT_ID: &str = "department_id";
    pub const PERSON_ID: &str = "person_id";
    pub const CREATED_AT: &str = "created_at";
    pub const UPDATED_AT: &str = "updated_at";
}

pub enum EmployeeFilter {
    Id(i32),
}
