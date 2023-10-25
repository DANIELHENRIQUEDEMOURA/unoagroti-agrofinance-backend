use actix_session::Session;
use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::duplicata::CriarComNParcelas as DuplicataCriarComNParcelas;
use crate::actors::duplicata::CriarComNParcelasEMovimentacaoEstoque as DuplicataCriarComNParcelasEMovimentacaoEstoque;

use crate::actors::duplicata_parcela::Listar as DuplicataParcelaListar;
use crate::actors::duplicata_parcela::Pegar as DuplicataParcelaPegar;

#[derive(Deserialize)]
struct InfoNovaNParcelas {
    centro_custo_id: i32,
    conta_id: i32,
    pessoa_id: i32,
    quantidade_parcelas: i16,
    valor_cobrado: bigdecimal::BigDecimal,
    data_lancamento: chrono::NaiveDate,
    data_vencimento_primeira_parcela: chrono::NaiveDate,
}

#[derive(Deserialize, Clone)]
pub struct SubInfoProdutoComprado {
    pub produto_id: i32,
    pub estoque_id: i32,
    pub quantidade: bigdecimal::BigDecimal,
    pub valor_cobrado: bigdecimal::BigDecimal,
}

#[derive(Deserialize)]
struct InfoNovaNParcelasMovimentacaoEstoque {
    centro_custo_id: i32,
    conta_id: i32,
    pessoa_id: i32,
    quantidade_parcelas: i16,
    data_lancamento: chrono::NaiveDate,
    data_vencimento_primeira_parcela: chrono::NaiveDate,
    produtos_comprados: Vec<SubInfoProdutoComprado>,
}

// ResType: Duplicata
#[post("/contas-a-pagar")]
async fn criar(
    session: Session,
    info: web::Json<InfoNovaNParcelas>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(DuplicataCriarComNParcelas {
            centro_custo_id: info.centro_custo_id,
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            conta_id: info.conta_id,
            pessoa_id: info.pessoa_id,
            data_lancamento: info.data_lancamento,
            data_vencimento_primeira_parcela: info.data_vencimento_primeira_parcela,
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            quantidade_parcelas: info.quantidade_parcelas,
            valor_cobrado: info.valor_cobrado.clone(),
            sinal: -1,
        })
        .await
    {
        Ok(Ok(duplicata)) => HttpResponse::Ok().json(duplicata),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: DuplicataParcela
#[get("/contas-a-pagar/{duplicata_parcela_id}")]
async fn pegar(duplicata_parcela_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(DuplicataParcelaPegar {
            id: *duplicata_parcela_id,
        })
        .await
    {
        Ok(Ok(parcela)) => HttpResponse::Ok().json(parcela),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<DuplicataParcelaFE>
#[get("/contas-a-pagar")]
async fn listar(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(DuplicataParcelaListar {
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
        })
        .await
    {
        Ok(Ok(duplicata_parcelas)) => HttpResponse::Ok().json(duplicata_parcelas),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Duplicata>
#[post("/contas-a-pagar/movimentacao-estoque")]
async fn criar_com_movimentacao_estoque(
    session: Session,
    info: web::Json<InfoNovaNParcelasMovimentacaoEstoque>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(DuplicataCriarComNParcelasEMovimentacaoEstoque {
            centro_custo_id: info.centro_custo_id,
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            conta_id: info.conta_id,
            pessoa_id: info.pessoa_id,
            data_lancamento: info.data_lancamento,
            data_vencimento_primeira_parcela: info.data_vencimento_primeira_parcela,
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            quantidade_parcelas: info.quantidade_parcelas,
            sinal: -1,
            produtos: info.produtos_comprados.clone(),
        })
        .await
    {
        Ok(Ok(duplicata)) => HttpResponse::Ok().json(duplicata),
        err => HttpResponse::InternalServerError().json(format!("Something went wrong {:?}", err)),
    }
}

// TODO
// Pode ser criado uma duplicata e já baixar ela na sequência
