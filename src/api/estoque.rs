use actix_session::Session;
use actix_web::{delete, get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::estoque::Atualizar as EstoqueAtualizar;
use crate::actors::estoque::Criar as EstoqueCriar;
use crate::actors::estoque::Listar as EstoqueListar;
use crate::actors::estoque::Pegar as EstoquePegar;
use crate::actors::estoque_produto::Atualizar as EstoqueProdutoAtualizar;
use crate::actors::estoque_produto::Criar as EstoqueProdutoCriar;
use crate::actors::estoque_produto::Deletar as EstoqueProdutoDeletar;
use crate::actors::estoque_produto::Listar as EstoqueProdutoListar;
use crate::actors::estoque_produto::Pegar as EstoqueProdutoPegar;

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

#[derive(Deserialize)]
struct InfoNovaMovimentacao {
    estoque_id: i32,
    produto_id: i32,
    quantidade: bigdecimal::BigDecimal,
    data: chrono::NaiveDate,
    sinal: i16,
}

#[derive(Deserialize)]
struct InfoAtualizarMovimentacao {
    id: i32,
    estoque_id: i32,
    produto_id: i32,
    quantidade: bigdecimal::BigDecimal,
    data: chrono::NaiveDate,
    sinal: i16,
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

// ResType: Vec<EstoqueProdutoFE>
#[get("/estoque/{estoque_id}/movimentacoes")]
async fn movimentacoes(estoque_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstoqueProdutoListar {
            estoque_id: *estoque_id,
        })
        .await
    {
        Ok(Ok(estoque_produtos)) => HttpResponse::Ok().json(estoque_produtos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: EstoqueProduto
#[post("/estoque/movimentacao")]
async fn movimentacao_criar(
    info: web::Json<InfoNovaMovimentacao>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstoqueProdutoCriar {
            estoque_id: info.estoque_id,
            produto_id: info.produto_id,
            quantidade: info.quantidade.clone(),
            data: info.data,
            sinal: info.sinal,
        })
        .await
    {
        Ok(Ok(estoque_produto)) => HttpResponse::Ok().json(estoque_produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: EstoqueProdutoFE
#[get("/estoque/movimentacao/{estoque_produto_id}")]
async fn movimentacao_pegar(
    estoque_produto_id: web::Path<i32>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstoqueProdutoPegar {
            id: *estoque_produto_id,
        })
        .await
    {
        Ok(Ok(estoque_produto)) => HttpResponse::Ok().json(estoque_produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: EstoqueProduto
#[put("/estoque/movimentacao")]
async fn movimentacao_atualizar(
    info: web::Json<InfoAtualizarMovimentacao>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstoqueProdutoAtualizar {
            id: info.id,
            estoque_id: info.estoque_id,
            produto_id: info.produto_id,
            quantidade: info.quantidade.clone(),
            data: info.data,
            sinal: info.sinal,
        })
        .await
    {
        Ok(Ok(estoque_produto)) => HttpResponse::Ok().json(estoque_produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: EstoqueProduto
#[delete("/estoque/movimentacao/{estoque_produto_id}")]
async fn movimentacao_deletar(
    estoque_produto_id: web::Path<i32>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstoqueProdutoDeletar {
            id: *estoque_produto_id,
        })
        .await
    {
        Ok(Ok(estoque_produto)) => HttpResponse::Ok().json(estoque_produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
