use actix_web::{get, web, web::Data, HttpResponse, Responder};

use crate::actors::AppState;

use crate::actors::tipo::Listar as TipoListar;
use crate::actors::tipo::Pegar as TipoPegar;

// ResType: Vec<TipoFE>
#[get("/praticas-agricolas")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(TipoListar {
            tipo: "PRATICAS_AGRICOLAS".to_string(),
        })
        .await
    {
        Ok(Ok(tipos)) => HttpResponse::Ok().json(tipos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: TipoFE
#[get("/pratica-agricola/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(TipoPegar { id: *id }).await {
        Ok(Ok(tipos)) => HttpResponse::Ok().json(tipos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
