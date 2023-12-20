use actix_session::Session;
use actix_web::{delete, get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::produto_valor::Atualizar as ProdutoValorAtualizar;
use crate::actors::produto_valor::Criar as ProdutoValorCriar;
use crate::actors::produto_valor::Deletar as ProdutoValorDeletar;
use crate::actors::produto_valor::Listar as ProdutoValoresListar;
use crate::actors::produto_valor::Pegar as ProdutoValorPegar;

#[derive(Deserialize)]
struct InfoNovoValor {
    produto_id: i32,
    cliente_fornecedor_id: Option<i32>,
    valor: bigdecimal::BigDecimal,
    data: chrono::NaiveDate,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    produto_id: i32,
    cliente_fornecedor_id: Option<i32>,
    valor: bigdecimal::BigDecimal,
    data: chrono::NaiveDate,
}

// ResType: ProdutoValor
#[post("/produto/valor")]
async fn criar(
    session: Session,
    info: web::Json<InfoNovoValor>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoValorCriar {
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            produto_id: info.produto_id,
            cliente_fornecedor_id: info.cliente_fornecedor_id,
            valor: info.valor.clone(),
            data: info.data,
        })
        .await
    {
        Ok(Ok(produto_valor)) => HttpResponse::Ok().json(produto_valor),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: ProdutoValor
#[get("/produto/valores/{valor_id}")]
async fn pegar(valor_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoValorPegar {
            valor_id: *valor_id,
        })
        .await
    {
        Ok(Ok(produto_valor)) => HttpResponse::Ok().json(produto_valor),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: ProdutoValor
#[put("/produto/valor")]
async fn atualizar(
    session: Session,
    info: web::Json<InfoAtualizar>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoValorAtualizar {
            id: info.id,
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            produto_id: info.produto_id,
            cliente_fornecedor_id: info.cliente_fornecedor_id,
            valor: info.valor.clone(),
            data: info.data,
        })
        .await
    {
        Ok(Ok(produto_valor)) => HttpResponse::Ok().json(produto_valor),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: ProdutoValor
#[delete("/produto/valor/{id}")]
async fn deletar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ProdutoValorDeletar { id: *id }).await {
        Ok(Ok(produto_valor)) => HttpResponse::Ok().json(produto_valor),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<ProdutoValor>
#[get("/produto/{id}/valores")]
async fn listar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ProdutoValoresListar { produto_id: *id }).await {
        Ok(Ok(produto_valores)) => HttpResponse::Ok().json(produto_valores),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
