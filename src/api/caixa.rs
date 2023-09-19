use actix_session::Session;
use actix_web::{get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::caixa::Atualizar as CaixaAtualizar;
use crate::actors::caixa::Criar as CaixaCriar;
use crate::actors::caixa::Listar as CaixaListar;
use crate::actors::caixa::Pegar as CaixaPegar;

use super::pegar_entidade_id_sessao;

#[derive(Deserialize)]
struct InfoNovo {
    conta_id: i32,
    nome: String,
    data: chrono::NaiveDate,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    conta_id: i32,
    nome: String,
    data: chrono::NaiveDate,
}

#[derive(Deserialize)]
struct InfoSelecionar {
    id: i32,
}

// ResType: Caixa
#[post("/caixa")]
async fn criar(
    session: Session,
    info: web::Json<InfoNovo>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(CaixaCriar {
            entidade_id: pegar_entidade_id_sessao(&session),
            conta_id: info.conta_id,
            nome: info.nome.clone(),
            data: info.data,
        })
        .await
    {
        Ok(Ok(caixa)) => HttpResponse::Ok().json(caixa),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Caixa
#[get("/caixa/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(CaixaPegar { id: *id }).await {
        Ok(Ok(caixa)) => HttpResponse::Ok().json(caixa),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Caixa
#[put("/caixa")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(CaixaAtualizar {
            id: info.id,
            conta_id: info.conta_id,
            nome: info.nome.clone(),
            data: info.data,
        })
        .await
    {
        Ok(Ok(caixa)) => HttpResponse::Ok().json(caixa),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Caixa>
#[get("/caixas")]
async fn listar(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(CaixaListar {
            entidade_id: pegar_entidade_id_sessao(&session),
        })
        .await
    {
        Ok(Ok(caixas)) => HttpResponse::Ok().json(caixas),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: None
#[put("/caixa/selecionar")]
async fn selecionar(info: web::Json<InfoSelecionar>, session: Session) -> impl Responder {
    if let Err(_) = session.insert("caixa_id", info.id) {
        return HttpResponse::InternalServerError();
    }

    HttpResponse::Ok()
}
