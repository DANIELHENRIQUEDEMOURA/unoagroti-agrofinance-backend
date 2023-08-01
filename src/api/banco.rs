use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::banco::{Criar as BancoCriar, Listar as BancoListar};

#[derive(Deserialize)]
struct InfoNovo {
    codigo: i32,
    nome: String,
}

#[post("/banco")]
async fn criar(info: web::Json<InfoNovo>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(BancoCriar {
            codigo: info.codigo,
            nome: info.nome.clone(),
        })
        .await
    {
        Ok(Ok(banco)) => HttpResponse::Ok().json(banco),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

#[get("/bancos")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(BancoListar {}).await {
        Ok(Ok(bancos)) => HttpResponse::Ok().json(bancos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
