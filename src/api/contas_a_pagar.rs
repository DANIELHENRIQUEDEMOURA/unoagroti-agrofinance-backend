use actix_session::Session;
use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::duplicata::{CriarComUmaParcela, Listar, Pegar};

#[derive(Deserialize)]
struct InfoNovaUmaParcela {
    centro_custo_id: i32,
    conta_id: i32,
    operacao_id: i32,
    pessoa_id: i32,
    valor_cobrado: bigdecimal::BigDecimal,
    valor_multa: bigdecimal::BigDecimal,
    valor_juros: bigdecimal::BigDecimal,
    valor_desconto: bigdecimal::BigDecimal,
    data_vencimento: chrono::NaiveDate,
}

// ResType: DuplicataDetalhe
#[post("/contas_a_pagar")]
async fn criar(
    session: Session,
    info: web::Json<InfoNovaUmaParcela>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(CriarComUmaParcela {
            centro_custo_id: info.centro_custo_id,
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            conta_id: info.conta_id,
            operacao_id: info.operacao_id,
            pessoa_id: info.pessoa_id,
            data_vencimento: info.data_vencimento,
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            valor_cobrado: info.valor_cobrado.clone(),
            valor_multa: info.valor_multa.clone(),
            valor_juros: info.valor_juros.clone(),
            valor_desconto: info.valor_desconto.clone(),
            sinal: -1,
        })
        .await
    {
        Ok(Ok(duplicata_detalhe)) => HttpResponse::Ok().json(duplicata_detalhe),
        err => HttpResponse::InternalServerError().json(format!("Something went wrong {:?}", err)),
    }
}

// ResType: Duplicata
#[get("/contas_a_pagar/{duplicata_id}")]
async fn pegar(duplicata_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(Pegar { id: *duplicata_id }).await {
        Ok(Ok(duplita)) => HttpResponse::Ok().json(duplita),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Duplicata>
#[get("/contas_a_pagar")]
async fn listar(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(Listar {
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
        })
        .await
    {
        Ok(Ok(duplitas)) => HttpResponse::Ok().json(duplitas),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// TODO
// Pode ser criado uma duplicata com varias dets dentro
// Pode ser criado uma duplicata e já baixar ela na sequência
