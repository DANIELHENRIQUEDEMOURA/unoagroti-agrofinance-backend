use actix_session::Session;
use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::centro_custo::{Criar as CentroCustoCriar, Listar as CentroCustoListar};

#[derive(Deserialize)]
struct InfoNovo {
    centro_custo_id: Option<i32>,
    nome: String,
    descricao: Option<String>,
}

// ResType: CentroCusto
#[post("/centro_custo")]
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

// ResType: Vec<CentroCusto>
#[get("/centro_custos")]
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
