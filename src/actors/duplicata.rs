use crate::models::duplicata::{Duplicata, NovaDuplicata};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Duplicata>")]
pub struct Criar {
    pub centro_custo_id: i32,
    pub entidade_id: i32,
    pub conta_id: i32,
    pub moeda_id: i32,
    pub operacao_id: i32,
    pub pessoa_id: i32,
    pub usuario_id: i32,
    pub numero_parcelas: i16,
    pub numero_parcelas_abertas: i16,
    pub valor_cobrado: bigdecimal::BigDecimal,
    pub valor_pago: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub valor_aberto: bigdecimal::BigDecimal,
    pub sinal: i16,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Duplicata>>")]
pub struct Listar {
    pub entidade_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Duplicata>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata::criar(
            &mut conn,
            NovaDuplicata {
                centro_custo_id: info.centro_custo_id,
                entidade_id: info.entidade_id,
                conta_id: info.conta_id,
                moeda_id: info.moeda_id,
                operacao_id: info.operacao_id,
                pessoa_id: info.pessoa_id,
                usuario_id: info.usuario_id,
                numero_parcelas: info.numero_parcelas,
                numero_parcelas_abertas: info.numero_parcelas_abertas,
                valor_cobrado: info.valor_cobrado,
                valor_pago: info.valor_pago,
                valor_multa: info.valor_multa,
                valor_juros: info.valor_juros,
                valor_desconto: info.valor_desconto,
                valor_aberto: info.valor_aberto,
                status: "A".to_string(),
                sinal: info.sinal,
                data_ultimo_pagamento: None,
            },
        )
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Duplicata>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata::listar_da_entidade(&mut conn, info.entidade_id)
    }
}
