use actix_session::Session;
use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::duplicata::CriarComNParcelas as DuplicataCriarComNParcelas;
use crate::actors::duplicata::CriarComNParcelasEMovimentacaoEstoque as DuplicataCriarComNParcelasEMovimentacaoEstoque;

use crate::actors::duplicata_parcela::Baixar as DuplicataParcelaBaixar;
use crate::actors::duplicata_parcela::Listar as DuplicataParcelaListar;
use crate::actors::duplicata_parcela::Pegar as DuplicataParcelaPegar;

use crate::actors::duplicata_parcela_hist::Estornar as DuplicataParcelaHistEstornar;
use crate::actors::duplicata_parcela_hist::Listar as DuplicataParcelaHistListar;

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
    cliente_fornecedor_id: i32,
    quantidade_parcelas: i16,
    data_lancamento: chrono::NaiveDate,
    data_vencimento_primeira_parcela: chrono::NaiveDate,
    produtos_comprados: Vec<SubInfoProdutoComprado>,
}

#[derive(Deserialize)]
struct InfoBaixarParcela {
    duplicata_parcela_id: i32,
    valor_pago: bigdecimal::BigDecimal,
    valor_multa: bigdecimal::BigDecimal,
    valor_juros: bigdecimal::BigDecimal,
    valor_desconto: bigdecimal::BigDecimal,
    detalhes: Option<String>,
    data_movimento: chrono::NaiveDate,
}

#[derive(Deserialize)]
struct InfoEstornarHist {
    duplicata_parcela_hist_id_estornar: i32,
    detalhes: Option<String>,
    data_movimento: chrono::NaiveDate,
}

// ResType: Duplicata
#[post("/contas-a-receber")]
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
            sinal: 1,
        })
        .await
    {
        Ok(Ok(duplicata)) => HttpResponse::Ok().json(duplicata),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: DuplicataParcela
#[get("/contas-a-receber/{duplicata_parcela_id}")]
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
#[get("/contas-a-receber")]
async fn listar(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(DuplicataParcelaListar {
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            sinal: 1,
        })
        .await
    {
        Ok(Ok(duplicata_parcelas)) => HttpResponse::Ok().json(duplicata_parcelas),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Duplicata>
#[post("/contas-a-receber/movimentacao-estoque")]
async fn criar_com_movimentacao_estoque(
    session: Session,
    info: web::Json<InfoNovaNParcelasMovimentacaoEstoque>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    // Gerar um map entre o SubInfoProdutoComprado do contas a receber e do contas a pagar
    let mut produtos: Vec<super::contas_pagar::SubInfoProdutoComprado> = Vec::new();
    for produto_comprado in &info.produtos_comprados {
        produtos.push(super::contas_pagar::SubInfoProdutoComprado {
            produto_id: produto_comprado.produto_id,
            estoque_id: produto_comprado.estoque_id,
            quantidade: produto_comprado.quantidade.clone(),
            valor_cobrado: produto_comprado.valor_cobrado.clone(),
        })
    }

    match db
        .send(DuplicataCriarComNParcelasEMovimentacaoEstoque {
            centro_custo_id: info.centro_custo_id,
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            conta_id: info.conta_id,
            cliente_fornecedor_id: info.cliente_fornecedor_id,
            data_lancamento: info.data_lancamento,
            data_vencimento_primeira_parcela: info.data_vencimento_primeira_parcela,
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            quantidade_parcelas: info.quantidade_parcelas,
            sinal: 1,
            produtos,
        })
        .await
    {
        Ok(Ok(duplicata)) => HttpResponse::Ok().json(duplicata),
        err => HttpResponse::InternalServerError().json(format!("Something went wrong {:?}", err)),
    }
}

// ResType: Vec<DuplicataParcelaHist>
#[get("/contas-a-receber/{duplicata_parcela_id}/hists")]
async fn listar_hists(
    duplicata_parcela_id: web::Path<i32>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(DuplicataParcelaHistListar {
            duplicata_parcela_id: *duplicata_parcela_id,
        })
        .await
    {
        Ok(Ok(hists)) => HttpResponse::Ok().json(hists),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<DuplicataParcelaHist>
#[post("/contas-a-receber/baixar")]
async fn baixar(
    session: Session,
    info: web::Json<InfoBaixarParcela>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(DuplicataParcelaBaixar {
            duplicata_parcela_id: info.duplicata_parcela_id,
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            valor: info.valor_pago.clone(),
            valor_multa: info.valor_multa.clone(),
            valor_juros: info.valor_juros.clone(),
            valor_desconto: info.valor_desconto.clone(),
            tipo_lancamento: "B".to_string(),
            detalhes: info.detalhes.clone(),
            data_movimento: info.data_movimento.clone(),
        })
        .await
    {
        Ok(Ok(hist)) => HttpResponse::Ok().json(hist),
        err => HttpResponse::InternalServerError().json(format!("Something went wrong {:?}", err)),
    }
}

// ResType: Vec<DuplicataParcelaHist>
#[post("/contas-a-receber/estornar")]
async fn estornar(
    session: Session,
    info: web::Json<InfoEstornarHist>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(DuplicataParcelaHistEstornar {
            duplicata_parcela_hist_id_estornar: info.duplicata_parcela_hist_id_estornar,
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            detalhes: info.detalhes.clone(),
            data_movimento: info.data_movimento,
        })
        .await
    {
        Ok(Ok(hist)) => HttpResponse::Ok().json(hist),
        err => HttpResponse::InternalServerError().json(format!("Something went wrong {:?}", err)),
    }
}

// TODO
// Pode ser criado uma duplicata e já baixar ela na sequência
