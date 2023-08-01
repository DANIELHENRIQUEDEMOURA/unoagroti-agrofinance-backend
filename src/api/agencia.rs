use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::agencia::{Criar as AgenciaCriar, Listar as AgenciaListar};

#[derive(Deserialize)]
struct InfoNova {
    banco_id: i32,
    codigo: i32,
    digito: i32,
}

#[post("/banco/agencia")]
async fn criar(info: web::Json<InfoNova>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(AgenciaCriar {
            banco_id: info.banco_id,
            codigo: info.codigo,
            digito: info.digito,
        })
        .await
    {
        Ok(Ok(agencia)) => HttpResponse::Ok().json(agencia),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

#[get("/banco/{banco_id}/agencias")]
async fn listar(banco_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(AgenciaListar {
            banco_id: *banco_id,
        })
        .await
    {
        Ok(Ok(agencias)) => HttpResponse::Ok().json(agencias),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
