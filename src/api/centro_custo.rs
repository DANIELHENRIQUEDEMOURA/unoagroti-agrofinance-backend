use actix_session::Session;
use actix_web::{delete, get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::centro_custo::Atualizar as CentroCustoAtualizar;
use crate::actors::centro_custo::Criar as CentroCustoCriar;
use crate::actors::centro_custo::Deletar as CentroCustoDeletar;
use crate::actors::centro_custo::Listar as CentroCustoListar;
use crate::actors::centro_custo::Pegar as CentroCustoPegar;

#[derive(Deserialize)]
struct InfoNovo {
    centro_custo_id: Option<i32>,
    nome: String,
    descricao: Option<String>,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    centro_custo_id: Option<i32>,
    nome: String,
    descricao: Option<String>,
}

// ResType: CentroCusto
#[post("/centro-custo")]
async fn criar(
    session: Session,
    info: web::Json<InfoNovo>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(CentroCustoCriar {
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            centro_custo_id: info.centro_custo_id,
            nome: info.nome.clone(),
            descricao: info.descricao.clone(),
        })
        .await
    {
        Ok(Ok(centro_custo)) => HttpResponse::Ok().json(centro_custo),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: CentroCusto
#[get("/centro-custo/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(CentroCustoPegar { id: *id }).await {
        Ok(Ok(centro_custo)) => HttpResponse::Ok().json(centro_custo),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: CentroCusto
#[put("/centro-custo")]
async fn atualizar(
    info: web::Json<InfoAtualizar>,
    session: Session,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(CentroCustoAtualizar {
            id: info.id,
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            centro_custo_id: info.centro_custo_id,
            nome: info.nome.clone(),
            descricao: info.descricao.clone(),
        })
        .await
    {
        Ok(Ok(centro_custo)) => HttpResponse::Ok().json(centro_custo),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: CentroCusto
#[delete("/centro-custo/{id}")]
async fn deletar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    crate::api_match_action_default!(db.send(CentroCustoDeletar { id: *id }).await)
}

// ResType: Vec<CentroCusto>
#[get("/centro-custos")]
async fn listar(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(CentroCustoListar {
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
        })
        .await
    {
        Ok(Ok(centro_custos)) => HttpResponse::Ok().json(centro_custos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
