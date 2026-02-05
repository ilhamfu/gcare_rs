use crate::server::{util::session::StateWithSession, RouteResult};

pub mod education;
pub mod education_template;
pub mod initial_study;
pub mod login;
pub mod new_user;
pub mod register;

#[async_trait::async_trait]
pub trait BodyParser {
    type Target;

    async fn parse(self, state: &StateWithSession) -> RouteResult<Self::Target>;
}
