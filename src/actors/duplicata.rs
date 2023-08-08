use crate::models::{
    duplicata::{Duplicata, NovaDuplicata},
    duplicata_detalhe::{DuplicataDetalhe, NovoDuplicataDetalhe},
};
use actix::{Handler, Message};
use bigdecimal::{BigDecimal, Zero};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<DuplicataDetalhe>")]
pub struct CriarComUmaParcela {
    pub centro_custo_id: i32,
    pub entidade_id: i32,
    pub conta_id: i32,
    pub operacao_id: i32,
    pub pessoa_id: i32,
    pub usuario_id: i32,
    pub valor_cobrado: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub sinal: i16,
    pub data_vencimento: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Duplicata>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Duplicata>>")]
pub struct Listar {
    pub entidade_id: i32,
}

impl Handler<CriarComUmaParcela> for DbActor {
    type Result = QueryResult<DuplicataDetalhe>;

    fn handle(&mut self, info: CriarComUmaParcela, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        let valor_aberto =
            info.valor_cobrado.clone() + info.valor_multa.clone() + info.valor_juros.clone()
                - info.valor_desconto.clone();

        let moeda = crate::services::moeda::pegar_pela_sigla(&mut conn, "R$".to_string());

        let moeda = match moeda {
            Ok(moeda) => moeda,
            Err(err) => return Err(err),
        };

        conn.transaction(|mut t| {
            let duplicata = crate::services::duplicata::criar(
                &mut t,
                NovaDuplicata {
                    centro_custo_id: info.centro_custo_id,
                    entidade_id: info.entidade_id,
                    conta_id: info.conta_id,
                    moeda_id: moeda.id,
                    operacao_id: info.operacao_id,
                    pessoa_id: info.pessoa_id,
                    usuario_id: info.usuario_id,
                    numero_parcelas: 1,
                    numero_parcelas_abertas: 1,
                    valor_cobrado: info.valor_cobrado.clone(),
                    valor_pago: BigDecimal::zero(),
                    valor_multa: info.valor_multa.clone(),
                    valor_juros: info.valor_juros.clone(),
                    valor_desconto: info.valor_desconto.clone(),
                    valor_aberto: valor_aberto.clone(),
                    status: "A".to_string(),
                    sinal: info.sinal,
                    data_ultimo_pagamento: None,
                },
            );

            match duplicata {
                Ok(duplicata) => crate::services::duplicata_detalhe::criar(
                    &mut t,
                    NovoDuplicataDetalhe {
                        duplicata_id: duplicata.id,
                        data_vencimento: info.data_vencimento,
                        numero_parcela: 1,
                        valor_cobrado: info.valor_cobrado,
                        valor_pago: BigDecimal::zero(),
                        valor_multa: info.valor_multa,
                        valor_juros: info.valor_juros,
                        valor_desconto: info.valor_desconto,
                        valor_aberto,
                        status: "A".to_string(),
                    },
                ),
                Err(err) => Err(err),
            }
        })
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Duplicata>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata::pegar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Duplicata>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata::listar_da_entidade(&mut conn, info.entidade_id)
    }
}
