use sqlx::PgConnection;

use super::{try_get_prefix, PrefixedFromRow};

#[derive(Debug)]
pub struct Department {
    pub id: i32,
    pub code: String,
    pub name: String,
}

impl std::fmt::Display for Department {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} - {}", self.code, self.name)
    }
}

impl PrefixedFromRow for Department {
    fn from_row_prefix(row: &sqlx::postgres::PgRow, prefix: &str) -> sqlx::Result<Self> {
        Ok(Self {
            id: try_get_prefix(row, prefix, "id")?,
            code: try_get_prefix(row, prefix, "code")?,
            name: try_get_prefix(row, prefix, "name")?,
        })
    }
}

pub struct DepartmentFilter {
    pub name_like: Option<String>,
    pub id_any: Option<Vec<i32>>,
    pub id_not_any: Option<Vec<i32>>,
}

pub async fn get_departments(
    conn: &mut PgConnection,
    filter: Option<DepartmentFilter>,
    limit: u32,
    offset: u32,
) -> sqlx::Result<Vec<Department>> {
    let mut qb = sqlx::QueryBuilder::new(
        "select 
            id as department__id, 
            name as department__name, 
            code as department__code 
        from department where 1=1 
        ",
    );

    if let Some(filter) = filter {
        if let Some(val) = filter.name_like {
            qb.push(" and name ilike ").push_bind(format!("%{val}%"));
        }
        if let Some(val) = filter.id_any {
            qb.push(" and id = ANY(").push_bind(val).push(")");
        }
        if let Some(val) = filter.id_not_any {
            qb.push(" and id <> ALL(").push_bind(val).push(")");
        }
    }

    qb.push(" order by name");
    qb.build()
        .try_map(|row| Department::from_row_prefix(&row, "department"))
        .fetch_all(conn)
        .await
}
