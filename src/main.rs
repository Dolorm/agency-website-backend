use anyhow::Context;
use axum::extract::State;
use axum::http::{header::AUTHORIZATION, HeaderMap};
use axum::routing::{get, post};
use axum::{debug_handler, Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{FromRow, PgPool};
use tokio::net::TcpListener;

mod error;

use error::Error;

#[derive(Deserialize, Serialize, Debug, FromRow)]
struct NewForm {
    username: String,
    email: String,
    socials: String,
    message: String,
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[debug_handler]
async fn get_form(headers: HeaderMap, State(ctx): State<Config>) -> Result<Json<Vec<NewForm>>> {
    let auth_header = headers.get(AUTHORIZATION).ok_or(Error::Unauthorized)?;
    let key = auth_header.to_str().map_err(|_| Error::Unauthorized)?;

    if key != ctx.key {
        return Err(Error::Unauthorized);
    }

    let user = sqlx::query_as!(
        NewForm,
        r#"
            SELECT username, email, socials, message
            FROM "user"
        "#,
    )
    .fetch_all(&ctx.db)
    .await
    .context("panic in retrieving forms")
    .unwrap();

    Ok(Json(user))
}

#[debug_handler]
async fn create_form(State(ctx): State<Config>, Json(req): Json<NewForm>) -> Result<Json<NewForm>> {
    let user_id = sqlx::query_scalar!(
        r#"
            INSERT INTO "user" (username, email, socials, message)
                VALUES ($1, $2, $3, $4)
            RETURNING
                user_id
        "#,
        req.username,
        req.email,
        req.socials,
        req.message,
    )
    .fetch_one(&ctx.db)
    .await
    .context("panic in inserting forms");

    Ok(Json(NewForm {
        username: req.username,
        email: req.email,
        socials: req.socials,
        message: req.message,
    }))
}

#[derive(Clone)]
struct Config {
    key: String,
    db: PgPool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    let url = dotenv::var("DATABASE_URL").unwrap();
    let key = dotenv::var("API_KEY").unwrap();

    let db = PgPoolOptions::new()
        .max_connections(50)
        .connect(&url)
        .await
        .context("could not connect to database_url")?;
    sqlx::migrate!().run(&db).await?;

    let context = Config { key, db };

    let router = Router::new()
        .route("/api/form", post(create_form))
        .route("/api/form", get(get_form))
        .with_state(context);

    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    let _ = axum::serve(listener, router.into_make_service())
        .await
        .context("error running HTTP server");
    Ok(())
}
