use actix_web::put;
use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::agencia::Atualizar as AgenciaAtualizar;
use crate::actors::agencia::Criar as AgenciaCriar;
use crate::actors::agencia::Listar as AgenciaListar;
use crate::actors::agencia::Pegar as AgenciaPegar;

#[derive(Deserialize)]
struct InfoNova {
    banco_id: i32,
    codigo: i32,
    digito: i32,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    banco_id: i32,
    codigo: i32,
    digito: i32,
}

// ResType: Agencia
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

// ResType: Agencia
#[get("/banco/agencia/{agencia_id}")]
async fn pegar(agencia_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db: actix::Addr<crate::actors::db::DbActor> = state.as_ref().db.clone();

    match db.send(AgenciaPegar { id: *agencia_id }).await {
        Ok(Ok(agencia)) => HttpResponse::Ok().json(agencia),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Agencia
#[put("/banco/agencia")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db: actix::Addr<crate::actors::db::DbActor> = state.as_ref().db.clone();

    match db
        .send(AgenciaAtualizar {
            id: info.id,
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

// ResType: Vec<Agencia>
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
