use super::{
    super::{Department, Employee, Patient, Person, PrefixedFromRow, User},
    Session,
};
use sqlx::{postgres::PgRow, PgConnection, Row};
pub async fn get_session_for_middleware(
    conn: &mut PgConnection,
    session_id: &str,
    device_id: &str,
) -> sqlx::Result<Option<SessionForMiddleware>> {
    let session = sqlx::query(
        "select 
            id as session__id,
            user_id as session__user_id,
            device_id as session__device_id,
            invalidated_at as session__invalidated_at,
            expired_at as session__expired_at,
            issued_at as session__issued_at,
            payload as session__payload
        from sessions
        where 
            id = $1
            and device_id = $2",
    )
    .bind(session_id)
    .bind(device_id)
    .try_map(|row| Session::from_row_prefix(&row, "session"))
    .fetch_optional(&mut *conn)
    .await?;

    Ok(if let Some(sess) = session {
        let user = if let Some(user_id) = sess.user_id {
            get_user_for_session(&mut *conn, user_id).await?
        } else {
            None
        };

        Some(SessionForMiddleware {
            session: sess,
            user: if let Some(usr) = user {
                let person = if let Some(person_id) = usr.person_id {
                    if let Some(psn) = get_person_for_user(&mut *conn, person_id).await? {
                        Some(PersonForSession {
                            employee: get_employee_for_user(&mut *conn, person_id).await?,
                            patient: get_patient_for_user(&mut *conn, person_id).await?,

                            person: psn,
                        })
                    } else {
                        None
                    }
                } else {
                    None
                };

                let roles = get_user_roles(&mut *conn, usr.id).await?;
                let permissions = Vec::new();

                Some(UserForSession {
                    user: usr,
                    person,
                    roles,
                    permissions,
                })
            } else {
                None
            },
        })
    } else {
        None
    })
}

async fn get_user_roles(conn: &mut PgConnection, user_id: i32) -> sqlx::Result<Vec<String>> {
    sqlx::query(
        "select r.id from roles r inner join user_role ur on ur.role_id = r.id where ur.user_id = $1",
    )
    .bind(user_id)
    .try_map(|row: PgRow| row.try_get("id"))
    .fetch_all(conn)
    .await
}
async fn get_user_permissions(conn: &mut PgConnection, user_id: i32) -> sqlx::Result<Vec<String>> {
    Ok(Vec::new())
}

async fn get_user_for_session(conn: &mut PgConnection, user_id: i32) -> sqlx::Result<Option<User>> {
    sqlx::query(
        r#"select 
            id as user__id,
            username as user__username,
            email as user__email,
            person_id as user__person_id,
            created_at as user__created_at,
            updated_at as user__updated_at
        from users 
        where id = $1"#,
    )
    .bind(user_id)
    .try_map(|row| User::from_row_prefix(&row, "user"))
    .fetch_optional(&mut *conn)
    .await
}

async fn get_person_for_user(
    conn: &mut PgConnection,
    person_id: i32,
) -> sqlx::Result<Option<Person>> {
    sqlx::query(
        r#"select 
            id as person__id,
            identity_number as person__identity_number,
            name as person__name,
            sex as person__sex,
            birthdate as person__birthdate
        from person 
        where id = $1"#,
    )
    .bind(person_id)
    .try_map(|row| Person::from_row_prefix(&row, "person"))
    .fetch_optional(&mut *conn)
    .await
}

async fn get_employee_for_user(
    conn: &mut PgConnection,
    person_id: i32,
) -> sqlx::Result<Option<EmployeeForSession>> {
    sqlx::query(
        r#"select
                    emp.person_id as employee__person_id,
                    emp.code as employee__code,
                    emp.supervisor_id as employee__supervisor_id,
                    emp.created_at as employee__created_at,
                    emp.updated_at as employee__updated_at,
                    dep.id as employee__department__id,
                    dep.name as employee__department__name,
                    dep.code as employee__department__code
                from employee emp 
                inner join department dep on emp.department_id = dep.id
                where emp.person_id = $1"#,
    )
    .bind(person_id)
    .try_map(|row| {
        Ok(EmployeeForSession {
            employee: Employee::from_row_prefix(&row, "employee")?,
            department: Department::from_row_prefix(&row, "employee__department")?,
        })
    })
    .fetch_optional(&mut *conn)
    .await
}

async fn get_patient_for_user(
    conn: &mut PgConnection,
    person_id: i32,
) -> sqlx::Result<Option<Patient>> {
    sqlx::query(
        r#"select
                person_id,
                code,
                registered_at,
                created_at,
                updated_at
            from patient
            where person_id = $1"#,
    )
    .bind(person_id)
    .try_map(|row| PrefixedFromRow::from_row_prefix(&row, "employee"))
    .fetch_optional(&mut *conn)
    .await
}

#[derive(Debug)]
pub struct UserForSession {
    pub(in crate::dto) user: User,
    pub person: Option<PersonForSession>,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

impl std::ops::Deref for UserForSession {
    type Target = User;
    fn deref(&self) -> &Self::Target {
        &self.user
    }
}

#[derive(Debug)]
pub struct PersonForSession {
    pub(in crate::dto) person: Person,
    pub employee: Option<EmployeeForSession>,
    pub patient: Option<Patient>,
}

impl PersonForSession {
    pub fn employee_name_and_department(&self) -> Option<String> {
        match self {
            Self {
                person: Person { name, .. },
                employee:
                    Some(EmployeeForSession {
                        department:
                            Department {
                                name: department_name,
                                ..
                            },
                        ..
                    }),
                ..
            } => Some(format!("{name} - {department_name}")),

            _ => None,
        }
    }
}

impl std::ops::Deref for PersonForSession {
    type Target = Person;
    fn deref(&self) -> &Self::Target {
        &self.person
    }
}

#[derive(Debug)]
pub struct EmployeeForSession {
    pub(in crate::dto) employee: Employee,
    pub department: Department,
}

impl std::ops::Deref for EmployeeForSession {
    type Target = Employee;
    fn deref(&self) -> &Self::Target {
        &self.employee
    }
}

#[derive(Debug)]
pub struct SessionForMiddleware {
    pub session: Session,
    pub user: Option<UserForSession>,
}

impl std::ops::Deref for SessionForMiddleware {
    type Target = Session;

    fn deref(&self) -> &Self::Target {
        &self.session
    }
}
