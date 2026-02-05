use std::sync::Arc;

use ::chrono::{Duration, Local};
use axum::{extract::State, response::Response};
use axum_extra::{extract::Query, headers::UserAgent as UserAgentHeader, TypedHeader};
use cookie::Cookie;
use sqlx::{types::chrono, Acquire};
use tower::Service;
use tower_cookies::Cookies;

use crate::{
    dto::{
        clear_session_auth, clear_session_payload, create_and_get_device,
        create_and_get_empty_session, extend_session_expiry_time, get_device_by_id,
        get_session_for_middleware, CreateDeviceInput, CreateEmptySessionInput, Session,
        SessionForMiddleware,
    },
    server::{IpExtractor, RouteResult},
    util::generate_ids,
};

pub static GCARE_DEVICE_IDENTIFIER_COOKIE: &str = "GCARE-DI";
pub static GCARE_SESSION_COOKIE: &str = "GCARE-SESSION";
pub static GCARE_REDIRECT_COOKIE: &str = "GCARE-REDIRECT";
pub static GCARE_SESSION_TIMEOUT: i64 = 7 * 24 * 3600;

#[derive(serde::Deserialize)]
pub struct RedirectToQuery {
    from: Option<String>,
}

pub async fn session_middleware(
    State(state): State<crate::server::state::AppRepo>,
    Query(q): Query<RedirectToQuery>,
    ip: IpExtractor,
    TypedHeader(ua): TypedHeader<UserAgentHeader>,
    cookies: Cookies,
    mut request: axum::extract::Request,
    mut next: axum::middleware::Next,
) -> RouteResult<Response> {
    let key = (&state.config.key).into();
    let cake = cookies.private(&key);

    if let Some(from) = q.from {
        cake.add(
            Cookie::build((GCARE_REDIRECT_COOKIE, from))
                .path("/")
                .build(),
        )
    } else {
        cake.remove(Cookie::build((GCARE_REDIRECT_COOKIE, "")).path("/").build())
    }

    let mut conn = state.pool.acquire().await.unwrap();

    let device_identifier = 'a: {
        let device_identifier_cookie = if let Some(item) = cake
            .get(GCARE_DEVICE_IDENTIFIER_COOKIE)
            .map(|item| item.value().to_string())
        {
            item
        } else {
            break 'a None;
        };

        get_device_by_id(&mut conn, &device_identifier_cookie).await?
    };

    let device = Arc::new(if let Some(device) = device_identifier {
        device
    } else {
        let created_device_candidate = CreateDeviceInput {
            id: generate_ids(32),
            name: None,
            user_agent: Some(ua.to_string()),
            ip_address: ip.map(|item| ToString::to_string(&item.0)),
        };

        let dev = create_and_get_device(&mut conn, created_device_candidate).await?;

        cake.add(
            Cookie::build((GCARE_DEVICE_IDENTIFIER_COOKIE, dev.id.to_owned()))
                .max_age(cookie::time::Duration::days(3650))
                .path("/")
                .build(),
        );

        dev
    });

    request.extensions_mut().insert(device.clone());

    let session_from_cookie = 'a: {
        let cookie = if let Some(item) = cake
            .get(GCARE_SESSION_COOKIE)
            .map(|item| item.value().to_string())
        {
            item
        } else {
            break 'a None;
        };

        get_session_for_middleware(&mut conn, &cookie, &device.id).await?
    };

    let (sess_id, sess) = {
        let sess = if let Some(sess) = session_from_cookie {
            let mut pool = conn.begin().await?;
            let mut clear_user = false;

            match sess {
                SessionForMiddleware {
                    session:
                        Session {
                            ref id,
                            expired_at: Some(val),
                            ..
                        },
                    user: Some(_),
                } if val > Local::now() => {
                    let expired_time = chrono::Local::now()
                        .checked_add_signed(Duration::seconds(GCARE_SESSION_TIMEOUT))
                        .ok_or(crate::server::errors::Error::other(
                            "error when initializing expired time",
                        ))?;
                    extend_session_expiry_time(&mut pool, id, expired_time).await?;
                }
                SessionForMiddleware {
                    session:
                        Session {
                            ref id,
                            expired_at: Some(_),
                            ..
                        },
                    user: Some(_),
                } => {
                    clear_session_auth(&mut pool, id).await?;
                    clear_user = true;
                }
                _ => {}
            }

            clear_session_payload(&mut pool, &sess.session.id).await?;

            pool.commit().await?;

            if clear_user {
                SessionForMiddleware {
                    session: Session {
                        user_id: None,
                        expired_at: None,
                        ..sess.session
                    },
                    user: None,
                }
            } else {
                sess
            }
        } else {
            let created = create_and_get_empty_session(
                &mut conn,
                CreateEmptySessionInput {
                    id: generate_ids(32),
                    device_id: device.id.to_owned(),
                    issued_at: chrono::Local::now(),
                },
            )
            .await?;

            SessionForMiddleware {
                session: created,
                user: None,
            }
        };
        (sess.session.id.to_owned(), Arc::new(sess))
    };

    request.extensions_mut().insert(sess.clone());

    let res = next.call(request).await.unwrap();

    cake.add(
        Cookie::build((GCARE_SESSION_COOKIE, sess_id))
            .max_age(cookie::time::Duration::seconds(GCARE_SESSION_TIMEOUT))
            .path("/")
            .build(),
    );

    Ok(res)
}
