use actix_session::Session;
use actix_web::{delete, get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::estoque::Atualizar as EstoqueAtualizar;
use crate::actors::estoque::Criar as EstoqueCriar;
use crate::actors::estoque::Deletar as EstoqueDeletar;
use crate::actors::estoque::Listar as EstoqueListar;
use crate::actors::estoque::Pegar as EstoquePegar;

use super::pegar_entidade_id_sessao;

#[derive(Deserialize)]
struct InfoNovo {
    nome: String,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    nome: String,
}

// ResType: Estoque
#[post("/estoque")]
async fn criar(
    session: Session,
    info: web::Json<InfoNovo>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstoqueCriar {
            entidade_id: pegar_entidade_id_sessao(&session),
            nome: info.nome.clone(),
        })
        .await
    {
        Ok(Ok(estoque)) => HttpResponse::Ok().json(estoque),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Estoque
#[get("/estoque/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(EstoquePegar { id: *id }).await {
        Ok(Ok(estoque)) => HttpResponse::Ok().json(estoque),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Estoque
#[put("/estoque")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstoqueAtualizar {
            id: info.id,
            nome: info.nome.clone(),
        })
        .await
    {
        Ok(Ok(estoque)) => HttpResponse::Ok().json(estoque),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Estoque
#[delete("/estoque/{id}")]
async fn deletar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    crate::api_match_action_default!(db.send(EstoqueDeletar { id: *id }).await)
}

// ResType: Vec<Estoque>
#[get("/estoques")]
async fn listar(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstoqueListar {
            entidade_id: pegar_entidade_id_sessao(&session),
        })
        .await
    {
        Ok(Ok(estoques)) => HttpResponse::Ok().json(estoques),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
