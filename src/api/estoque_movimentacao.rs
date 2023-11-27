use actix_web::{delete, get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::estoque_produto::Atualizar as EstoqueProdutoAtualizar;
use crate::actors::estoque_produto::Criar as EstoqueProdutoCriar;
use crate::actors::estoque_produto::Deletar as EstoqueProdutoDeletar;
use crate::actors::estoque_produto::Paginacao as EstoqueProdutoPaginacao;
use crate::actors::estoque_produto::PaginacaoFiltros as EstoqueProdutoPaginacaoFiltros;
use crate::actors::estoque_produto::Pegar as EstoqueProdutoPegar;

#[derive(Deserialize)]
struct InfoNova {
    estoque_id: i32,
    produto_id: i32,
    quantidade: bigdecimal::BigDecimal,
    data: chrono::NaiveDate,
    sinal: i16,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    estoque_id: i32,
    produto_id: i32,
    quantidade: bigdecimal::BigDecimal,
    data: chrono::NaiveDate,
    sinal: i16,
}

#[derive(Deserialize)]
struct FiltroPaginacao {
    produto: Option<String>,
    quantidade: Option<bigdecimal::BigDecimal>,
    data: Option<chrono::NaiveDate>,
}

// ResType: EstoqueProduto
#[post("/estoque/movimentacao")]
async fn criar(info: web::Json<InfoNova>, state: Data<AppState>) -> impl Responder {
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
async fn pegar(estoque_produto_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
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
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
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
async fn deletar(estoque_produto_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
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

// ResType: PaginateData<Vec<EstoqueProdutoFE>>
#[get("/estoque/{estoque_id}/movimentacoes")]
async fn paginate(
    pagination: actix_web_pagination::Pagination,
    filtros: web::Query<FiltroPaginacao>,
    estoque_id: web::Path<i32>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(EstoqueProdutoPaginacao {
            estoque_id: *estoque_id,
            filtros: EstoqueProdutoPaginacaoFiltros {
                produto: filtros.produto.clone(),
                quantidade: filtros.quantidade.clone(),
                data: filtros.data,
            },
            pagination,
        })
        .await
    {
        Ok(Ok(estoque_produtos)) => HttpResponse::Ok().json(estoque_produtos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
