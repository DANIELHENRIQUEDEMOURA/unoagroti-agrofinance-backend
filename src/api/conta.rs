use actix_session::Session;
use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::conta::{Criar as ContaCriar, Listar as ContaListar};

#[derive(Deserialize)]
struct InfoNova {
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
