use axum::{http::StatusCode, response::IntoResponse};
use maud::html;

use crate::dto::SessionErrorsPayload;

impl IntoResponse for SessionErrorsPayload {
    fn into_response(self) -> axum::response::Response {
        let errors = self.0.into_iter();

        (
            StatusCode::UNPROCESSABLE_ENTITY,
            html! {
                @for (error_id,error_message) in errors {
                    span class="text-alert-negative text-sm" id=(error_id) hx-swap-oob="true" {(error_message)}
                }
            },
        )
            .into_response()
    }
}
