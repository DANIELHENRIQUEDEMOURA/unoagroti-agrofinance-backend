use crate::{
    match_ok_return_err,
    models::{
        duplicata_parcela::{DuplicataParcela, DuplicataParcelaFE},
        duplicata_parcela_hist::{DuplicataParcelaHist, NovaDuplicataParcelaHist},
    },
};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<DuplicataParcela>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<DuplicataParcelaFE>>")]
pub struct Listar {
    pub entidade_id: i32,
    pub sinal: i16,
}

#[derive(Message)]
#[rtype(result = "QueryResult<DuplicataParcelaHist>")]
pub struct Baixar {
    pub duplicata_parcela_id: i32,
    pub usuario_id: i32,
    pub valor: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub tipo_lancamento: String,
    pub detalhes: Option<String>,
    pub data_movimento: chrono::NaiveDate,
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<DuplicataParcela>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata_parcela::pegar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<DuplicataParcelaFE>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata_parcela::listar_fe_da_entidade(
            &mut conn,
            info.entidade_id,
            info.sinal,
        )
    }
}

impl Handler<Baixar> for DbActor {
    type Result = QueryResult<DuplicataParcelaHist>;

    fn handle(&mut self, info: Baixar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        // Para realizar a baixar é preciso:
        // 1 - Criar uma Hist de baixa
        // 2 - Atualizar os valores e status na parcela
        // 3 - Atualizar os valores e status na duplicata

        conn.transaction(|mut t| {
            let parcela = crate::match_ok_return_err!(crate::services::duplicata_parcela::pegar(
                &mut t,
                info.duplicata_parcela_id
            ));

            let hist = crate::services::duplicata_parcela_hist::criar(
                &mut t,
                NovaDuplicataParcelaHist {
                    duplicata_parcela_id: info.duplicata_parcela_id,
                    usuario_id: info.usuario_id,
                    valor: info.valor,
                    valor_multa: info.valor_multa,
                    valor_juros: info.valor_juros,
                    valor_desconto: info.valor_desconto,
                    tipo_lancamento: info.tipo_lancamento,
                    detalhes: info.detalhes,
                    data_movimento: info.data_movimento,
                },
            );

            let hist = match_ok_return_err!(hist);

            let _ = crate::match_ok_return_err!(
                crate::services::duplicata_parcela::atualizar_valores_e_status(
                    &mut t,
                    info.duplicata_parcela_id,
                )
            );

            let _ = crate::match_ok_return_err!(
                crate::services::duplicata::atualizar_valores_e_status(
                    &mut t,
                    parcela.duplicata_id,
                )
            );

            Ok(hist)
        })
    }
}
