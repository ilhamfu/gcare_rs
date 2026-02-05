use crate::{
    dto::{
        body_parser::BodyParser, is_unmapped_employee_with_id_existst,
        is_valid_employee_mapping_request_exists_by_user_id, RequestMapEmployeeInput,
    },
    server::{util::session::StateWithSession, RouteResult},
};

#[derive(serde::Deserialize)]
pub struct NewUserEmployeeBody {
    pub confirm: String,
    pub employee_id: i32,
}

impl NewUserEmployeeBody {
    async fn _parse(self, state: &StateWithSession) -> RouteResult<RequestMapEmployeeInput> {
        let mut input: RequestMapEmployeeInput = Default::default();

        if self.confirm != "true" {
            return Err(crate::server::errors::Error::other(
                "Checkbox konfirmasi tidak di centang",
            ));
        }

        let mut conn = state.pool.acquire().await?;
        if let Some(user_id) = state.session.user_id {
            if is_valid_employee_mapping_request_exists_by_user_id(&mut conn, user_id).await? {
                return Err(crate::server::errors::Error::other(
                    "User sudah melakukan permintaan mapping ke pegawai",
                ));
            }
            input.user_id = user_id;
        } else {
            return Err(crate::server::errors::Error::other(
                "Sesi bukan sesi aktif ( tidak ada user yang log in )",
            ));
        }

        match is_unmapped_employee_with_id_existst(&mut conn, self.employee_id).await? {
            (false, _) => {
                return Err(crate::server::errors::Error::other(
                    "Pegawai tidak terdaftar",
                ));
            }
            (_, true) => {
                return Err(crate::server::errors::Error::other(
                    "Pegawai sudah di mapping",
                ));
            }
            _ => {}
        }

        input.employee_id = self.employee_id;

        Ok(input)
    }
}

#[async_trait::async_trait]
impl BodyParser for NewUserEmployeeBody {
    type Target = RequestMapEmployeeInput;
    async fn parse(self, state: &StateWithSession) -> RouteResult<Self::Target> {
        self._parse(state).await
    }
}
