use std::sync::Arc;

use axum::extract::OriginalUri;

use crate::{
    dto::SessionForMiddleware,
    server::{state::AppRepo, util::redirect_or_back::RedirectOrBack},
};

pub struct LoggedInState {
    pub session: Arc<SessionForMiddleware>,
    pub state: AppRepo,
    pub original_url: OriginalUri,
    pub redirect: RedirectOrBack,
}
