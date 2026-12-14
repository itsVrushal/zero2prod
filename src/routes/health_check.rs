use actix_web::HttpResponse;

/// Returns `200 OK` with an empty body to indicate service health.
pub async fn health_check() -> HttpResponse {
    HttpResponse::Ok().finish()
}
