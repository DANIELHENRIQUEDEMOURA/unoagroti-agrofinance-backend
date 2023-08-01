use actix_session::Session;
use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::duplicata::{Criar as DuplicataCriar, Listar as DuplicataListar};

#[derive(Deserialize)]
struct InfoNova {
    centro_custo_id: i32,
    conta_id: i32,
    moeda_id: i32,
    operacao_id: i32,
    pessoa_id: i32,
    numero_parcelas: i16,
    numero_parcelas_abertas: i16,
    valor_cobrado: bigdecimal::BigDecimal,
    valor_pago: bigdecimal::BigDecimal,
    valor_multa: bigdecimal::BigDecimal,
    valor_juros: bigdecimal::BigDecimal,
    valor_desconto: bigdecimal::BigDecimal,
    valor_aberto: bigdecimal::BigDecimal,
    sinal: i16,
}

#[post("/duplicata")]
async fn criar(
    session: Session,
    info: web::Json<InfoNova>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(DuplicataCriar {
            centro_custo_id: info.centro_custo_id,
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            conta_id: info.conta_id,
            moeda_id: info.moeda_id,
            operacao_id: info.operacao_id,
            pessoa_id: info.pessoa_id,
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            numero_parcelas: info.numero_parcelas,
            numero_parcelas_abertas: info.numero_parcelas_abertas,
            valor_cobrado: info.valor_cobrado.clone(),
            valor_pago: info.valor_pago.clone(),
            valor_multa: info.valor_multa.clone(),
            valor_juros: info.valor_juros.clone(),
            valor_desconto: info.valor_desconto.clone(),
            valor_aberto: info.valor_aberto.clone(),
            sinal: info.sinal,
        })
        .await
    {
        Ok(Ok(duplicata)) => HttpResponse::Ok().json(duplicata),
        err => HttpResponse::InternalServerError().json(format!("Something went wrong {:?}", err)),
    }
}

#[get("/duplicatas")]
async fn listar(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(DuplicataListar {
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
        })
        .await
    {
        Ok(Ok(duplitas)) => HttpResponse::Ok().json(duplitas),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// TODO
// Pode ser criado uma duplicata com só uma det dentro
// Pode ser criado uma duplicata com varias dets dentro
// Pode ser criado uma duplicata e já baixar ela na sequência