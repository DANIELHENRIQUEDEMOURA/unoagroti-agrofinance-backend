use actix_web::{delete, get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::fazenda::Atualizar as FazendaAtualizar;
use crate::actors::fazenda::Criar as FazendaCriar;
use crate::actors::fazenda::Deletar as FazendaDeletar;
use crate::actors::fazenda::Listar as FazendasListar;
use crate::actors::fazenda::Pegar as FazendaPegar;

#[derive(Deserialize)]
struct InfoNova {
    responsavel_id: i32,
    nome: String,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    responsavel_id: i32,
    nome: String,
}

// ResType: Fazenda
#[post("/fazenda")]
async fn criar(info: web::Json<InfoNova>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(FazendaCriar {
            responsavel_id: info.responsavel_id,
            nome: info.nome.clone(),
        })
        .await
    {
        Ok(Ok(fazenda)) => HttpResponse::Ok().json(fazenda),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Fazenda
#[put("/fazenda")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(FazendaAtualizar {
            id: info.id,
            responsavel_id: info.responsavel_id,
            nome: info.nome.clone(),
        })
        .await
    {
        Ok(Ok(fazenda)) => HttpResponse::Ok().json(fazenda),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Fazenda
#[get("/fazenda/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(FazendaPegar { id: *id }).await {
        Ok(Ok(fazenda)) => HttpResponse::Ok().json(fazenda),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Fazenda
#[delete("/fazenda/{id}")]
async fn deletar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(FazendaDeletar { id: *id }).await {
        Ok(Ok(fazenda)) => HttpResponse::Ok().json(fazenda),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Fazenda>
#[get("/fazendas")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(FazendasListar {}).await {
        Ok(Ok(fazendas)) => HttpResponse::Ok().json(fazendas),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
