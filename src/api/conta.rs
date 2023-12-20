use actix_session::Session;
use actix_web::{delete, get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::conta::Atualizar as ContaAtualizar;
use crate::actors::conta::Criar as ContaCriar;
use crate::actors::conta::Deletar as ContaDeletar;
use crate::actors::conta::Listar as ContaListar;
use crate::actors::conta::Pegar as ContaPegar;

#[derive(Deserialize)]
struct InfoNova {
    nome: String,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    nome: String,
}

// ResType: Conta
#[post("/conta")]
async fn criar(
    session: Session,
    info: web::Json<InfoNova>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ContaCriar {
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            nome: info.nome.clone(),
        })
        .await
    {
        Ok(Ok(conta)) => HttpResponse::Ok().json(conta),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Conta
#[get("/conta/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ContaPegar { id: *id }).await {
        Ok(Ok(conta)) => HttpResponse::Ok().json(conta),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Conta
#[put("/conta")]
async fn atualizar(
    session: Session,
    info: web::Json<InfoAtualizar>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ContaAtualizar {
            id: info.id,
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            nome: info.nome.clone(),
        })
        .await
    {
        Ok(Ok(conta)) => HttpResponse::Ok().json(conta),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Conta
#[delete("/conta/{id}")]
async fn deletar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    crate::api_match_action_default!(db.send(ContaDeletar { id: *id }).await)
}

// ResType: Vec<Conta>
#[get("/contas")]
async fn listar(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ContaListar {
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
        })
        .await
    {
        Ok(Ok(contas)) => HttpResponse::Ok().json(contas),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
