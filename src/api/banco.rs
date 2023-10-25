use actix_web::put;
use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::banco::Atualizar as BancoAtualizar;
use crate::actors::banco::Criar as BancoCriar;
use crate::actors::banco::Listar as BancoListar;
use crate::actors::banco::Pegar as BancoPegar;

#[derive(Deserialize)]
struct InfoNovo {
    codigo: i32,
    nome: String,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    codigo: i32,
    nome: String,
}

// ResType: Banco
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

// ResType: Banco
#[get("/banco/{banco_id}")]
async fn pegar(banco_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(BancoPegar { id: *banco_id }).await {
        Ok(Ok(banco)) => HttpResponse::Ok().json(banco),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Banco
#[put("/banco")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(BancoAtualizar {
            id: info.id,
            codigo: info.codigo,
            nome: info.nome.clone(),
        })
        .await
    {
        Ok(Ok(banco)) => HttpResponse::Ok().json(banco),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Banco>
#[get("/bancos")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(BancoListar {}).await {
        Ok(Ok(bancos)) => HttpResponse::Ok().json(bancos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
