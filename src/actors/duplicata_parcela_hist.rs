use crate::models::duplicata_parcela_hist::{DuplicataParcelaHist, NovaDuplicataParcelaHist};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<DuplicataParcelaHist>>")]
pub struct Listar {
    pub duplicata_parcela_id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<DuplicataParcelaHist>")]
pub struct Estornar {
    pub duplicata_parcela_hist_id_estornar: i32,
    pub usuario_id: i32,
    pub detalhes: Option<String>,
    pub data_movimento: chrono::NaiveDate,
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<DuplicataParcelaHist>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata_parcela_hist::listar_da_parcela(
            &mut conn,
            info.duplicata_parcela_id,
        )
    }
}

impl Handler<Estornar> for DbActor {
    type Result = QueryResult<DuplicataParcelaHist>;

    fn handle(&mut self, info: Estornar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        // Para realizar o estorno é preciso:
        // 1 - Criar uma Hist de estorno
        // 2 - Atualizar os valores e status na parcela
        // 3 - Atualizar os valores e status na duplicata
        // 4 - Se a duplicata for estornada por completo e ela tem produtos vinculados, remover as movimentações no estoque

        conn.transaction(|mut t| {
            let hist_estornar =
                crate::match_ok_return_err!(crate::services::duplicata_parcela_hist::pegar(
                    &mut t,
                    info.duplicata_parcela_hist_id_estornar
                ));

            let hist = crate::services::duplicata_parcela_hist::criar(
                &mut t,
                NovaDuplicataParcelaHist {
                    duplicata_parcela_id: hist_estornar.duplicata_parcela_id,
                    usuario_id: info.usuario_id,
                    valor: hist_estornar.valor,
                    valor_multa: hist_estornar.valor_multa,
                    valor_juros: hist_estornar.valor_juros,
                    valor_desconto: hist_estornar.valor_desconto,
                    tipo_lancamento: "E".to_string(),
                    detalhes: info.detalhes,
                    data_movimento: info.data_movimento,
                },
            );

            let hist = crate::match_ok_return_err!(hist);

            let parcela = crate::match_ok_return_err!(
                crate::services::duplicata_parcela::atualizar_valores_e_status(
                    &mut t,
                    hist_estornar.duplicata_parcela_id,
                )
            );

            let duplicata = crate::match_ok_return_err!(
                crate::services::duplicata::atualizar_valores_e_status(
                    &mut t,
                    parcela.duplicata_id,
                )
            );

            if duplicata.status == "E" {
                let detalhes = crate::match_ok_return_err!(
                    crate::services::duplicata_detalhe::listar_da_duplicata(&mut t, duplicata.id)
                );

                let mut detalhe_ids = Vec::<i32>::new();
                for detalhe in detalhes {
                    detalhe_ids.push(detalhe.id)
                }

                if !detalhe_ids.is_empty() {
                    let _ = crate::match_ok_return_err!(
                        crate::services::estoque_produto::deletar_pelo_duplica_detalhe_ids(
                            &mut t,
                            detalhe_ids
                        )
                    );
                }
            }

            Ok(hist)
        })
    }
}
