use actix_web::{HttpResponse, web};
use chrono::Utc;
use sqlx::PgPool;
use tracing::Instrument;
use uuid::Uuid;

/// URL-encoded form payload for creating a newsletter subscription.
#[derive(serde::Deserialize)]
pub struct FormData {
    email: String,
    name: String,
}
/// Handles `POST /subscriptions` by persisting a new subscriber to PostgreSQL.
#[tracing::instrument(
    name = "Adding a new subscriber",
    skip(form, pool),
    fields(
        // request_id = %Uuid::new_v4(),
        subscriber_email = %form.email,
        subscriber_name = %form.name
    )
)]
pub async fn subscribe(
    form: web::Form<FormData>,
    pool: web::Data<PgPool>, // Renamed!
) -> HttpResponse {
    match insert_subscriver(&pool, &form).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }

    // match sqlx::query!(
    //     r#"
    //     INSERT INTO subscriptions (id, email, name, subscribed_at)
    //     VALUES($1, $2, $3, $4)
    //     "#,
    //     Uuid::new_v4(),
    //     form.email,
    //     form.name,
    //     Utc::now()
    // )
    // .execute(pool.get_ref())
    // .await
    // {
    //     Ok(_) => HttpResponse::Ok().finish(),
    //     Err(e) => {
    //         tracing::error!("Faied to execute query:{:?}", e);
    //         HttpResponse::InternalServerError().finish()
    //     }
    // }
}

/// Inserts a new subscriber record into the `subscriptions` table.
#[tracing::instrument(
    name = "Sacing new subscriber details in the database",
    skip(form, pool)
)]
pub async fn insert_subscriver(pool: &PgPool, form: &FormData) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
INSERT INTO subscriptions (id, email, name, subscribed_at)
VALUES ($1, $2, $3, $4)
"#,
        Uuid::new_v4(),
        form.email,
        form.name,
        Utc::now()
    )
    .execute(pool)
    .await
    .map_err(|e| {
        tracing::error!("Faied to execute query:{:?}", e);
        e
    })?;
    Ok(())
}
