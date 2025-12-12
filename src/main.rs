use anyhow::Context;
use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::net::TcpListener;

#[derive(Deserialize, Debug)]
struct NewForm {
    name: String,
    email: String,
    links: String,
    message: String,
}

async fn get_form(State(ctx): State<PgPool>) -> String {
    let user = sqlx::query!(
        r#"
            SELECT *
            FROM "user"
        "#
    )
    .fetch_all(&ctx)
    .await
    .unwrap();

    format!("{user:?}")
}

async fn create_form(State(ctx): State<PgPool>, Json(req): Json<NewForm>) -> String {
    let user_id = sqlx::query_scalar!(
        r#"
            INSERT INTO "user" (username, email, socials, message)
                VALUES ($1, $2, $3, $4)
            RETURNING
                user_id
        "#,
        req.name,
        req.email,
        req.links,
        req.message,
    )
    .fetch_one(&ctx)
    .await
    .unwrap();

    format!("{user_id:?}")

    //Ok(Json(NewForm {
    //    name: req.name,
    //    email: req.email,
    //    links: req.links,
    //    message: req.message,
    //}))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    let key = "DATABASE_URL";
    let url = dotenv::var(key).unwrap();
    let db = PgPoolOptions::new()
        .max_connections(50)
        .connect(&url)
        .await
        .context("could not connect to database_url")?;
    sqlx::migrate!().run(&db).await?;

    let router = Router::new()
        .route("/api/form", post(create_form))
        .route("/api/form", get(get_form))
        .with_state(db.clone());

    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    let _ = axum::serve(listener, router.into_make_service())
        .await
        .context("error running HTTP server");
    Ok(())
}
