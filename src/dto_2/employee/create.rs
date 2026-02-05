use sqlx::PgConnection;

pub struct CreateEmployeeInput {
    pub person_id: i32,
    pub employee_code: String,
    pub department_id: i32,
}

impl CreateEmployeeInput {
    pub async fn execute(self, conn: &mut PgConnection) -> Result<i32, sqlx::Error> {
        sqlx::query("insert into employee (person_id, code, department_id) values ($1,$2,$3) ")
            .bind(self.person_id)
            .bind(self.employee_code)
            .bind(self.department_id)
            .execute(&mut *conn)
            .await?;

        Ok(self.person_id)
    }
}
