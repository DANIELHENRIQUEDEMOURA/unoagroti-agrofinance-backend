use actix_web::{get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::estado::Atualizar as EstadoAtualizar;
use crate::actors::estado::Criar as EstadoCriar;
use crate::actors::estado::Listar as EstadosListar;
use crate::actors::estado::Pegar as EstadoPegar;

#[derive(Deserialize)]
struct InfoCriar {
    nome: String,
    sigla: String,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    nome: String,
    sigla: String,
}

// ResType: Estado
#[post("/estado")]
async fn criar(info: web::Json<InfoCriar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstadoCriar {
            nome: info.nome.clone(),
            sigla: info.sigla.clone(),
        })
        .await
    {
        Ok(Ok(estado)) => HttpResponse::Ok().json(estado),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Estado
#[get("/estado/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(EstadoPegar { id: *id }).await {
        Ok(Ok(estado)) => HttpResponse::Ok().json(estado),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Estado
#[put("/estado")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstadoAtualizar {
            id: info.id,
            nome: info.nome.clone(),
            sigla: info.sigla.clone(),
        })
        .await
    {
        Ok(Ok(estado)) => HttpResponse::Ok().json(estado),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Estado>
#[get("/estados")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(EstadosListar {}).await {
        Ok(Ok(estados)) => HttpResponse::Ok().json(estados),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
