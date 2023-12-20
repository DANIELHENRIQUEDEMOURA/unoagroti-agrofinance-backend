use bigdecimal::Zero;
use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::centro_custos::dsl as dsl_centro_custos,
    db::schema::duplicata_parcela_hists::dsl as dsl_duplicata_parcela_hists,
    db::schema::duplicata_parcelas::dsl,
    db::schema::duplicatas::dsl as dsl_duplicatas,
    db::schema::pessoas::dsl as dsl_pessoas,
    models::{
        duplicata_parcela::{DuplicataParcela, DuplicataParcelaFE, NovaDuplicataParcela},
        duplicata_parcela_hist::DuplicataParcelaHist,
    },
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_parcela: NovaDuplicataParcela,
) -> QueryResult<DuplicataParcela> {
    diesel::insert_into(dsl::duplicata_parcelas)
        .values(duplicata_parcela)
        .get_result::<DuplicataParcela>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataParcela> {
    dsl::duplicata_parcelas
        .filter(dsl::id.eq(id))
        .get_result::<DuplicataParcela>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_parcela: DuplicataParcela,
) -> QueryResult<DuplicataParcela> {
    diesel::update(dsl::duplicata_parcelas)
        .filter(dsl::id.eq(duplicata_parcela.id))
        .set((
            dsl::duplicata_id.eq(duplicata_parcela.duplicata_id),
            dsl::data_vencimento.eq(duplicata_parcela.data_vencimento),
            dsl::numero_parcela.eq(duplicata_parcela.numero_parcela),
            dsl::valor_cobrado.eq(duplicata_parcela.valor_cobrado),
            dsl::valor_pago.eq(duplicata_parcela.valor_pago),
            dsl::valor_multa.eq(duplicata_parcela.valor_multa),
            dsl::valor_juros.eq(duplicata_parcela.valor_juros),
            dsl::valor_desconto.eq(duplicata_parcela.valor_desconto),
            dsl::valor_aberto.eq(duplicata_parcela.valor_aberto),
            dsl::status.eq(duplicata_parcela.status),
            dsl::data_ultimo_pagamento.eq(duplicata_parcela.data_ultimo_pagamento),
        ))
        .get_result::<DuplicataParcela>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataParcela> {
    diesel::delete(dsl::duplicata_parcelas)
        .filter(dsl::id.eq(id))
        .get_result::<DuplicataParcela>(conn)
}

pub fn listar_fe_da_entidade(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
    sigla: i16,
) -> QueryResult<Vec<DuplicataParcelaFE>> {
    dsl::duplicata_parcelas
        .inner_join(
            dsl_duplicatas::duplicatas
                .inner_join(dsl_pessoas::pessoas)
                .inner_join(dsl_centro_custos::centro_custos),
        )
        .select((
            dsl::id,                         // id
            dsl_centro_custos::nome,         // centro_custo
            dsl_pessoas::nome,               // pessoa
            dsl_duplicatas::data_lancamento, // data_lancamento
            dsl::data_vencimento,            // data_vencimento
            dsl::valor_cobrado,              // valor_cobrado
            dsl::valor_aberto,               // valor_aberto
            dsl::status,                     // status
        ))
        .filter(dsl_duplicatas::entidade_id.eq(entidade_id))
        .filter(dsl_duplicatas::sinal.eq(sigla))
        .order_by((
            dsl::data_vencimento.desc(),
            dsl_duplicatas::data_lancamento.desc(),
        ))
        .get_results::<DuplicataParcelaFE>(conn)
}

pub fn atualizar_valores_e_status(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataParcela> {
    let hists = dsl_duplicata_parcela_hists::duplicata_parcela_hists
        .filter(dsl_duplicata_parcela_hists::duplicata_parcela_id.eq(id))
        .order(dsl_duplicata_parcela_hists::id)
        .get_results::<DuplicataParcelaHist>(conn);

    let hists = crate::match_ok_return_err!(hists);

    let mut valor_cobrado = bigdecimal::BigDecimal::zero();
    let mut valor_pago = bigdecimal::BigDecimal::zero();
    let mut valor_multa = bigdecimal::BigDecimal::zero();
    let mut valor_juros = bigdecimal::BigDecimal::zero();
    let mut valor_desconto = bigdecimal::BigDecimal::zero();

    let mut tipo_lancamento_ultimas_mov_nao_estorno = Vec::<String>::new();
    let mut data_ultimo_pagamento: Option<chrono::NaiveDate> = None;

    for hist in hists {
        let mut tipo_lancamento = hist.tipo_lancamento.clone();
        let mut multiplicador = 1;

        if hist.tipo_lancamento == "E" {
            multiplicador = -1;
            tipo_lancamento = tipo_lancamento_ultimas_mov_nao_estorno.pop().unwrap();
        } else {
            tipo_lancamento_ultimas_mov_nao_estorno.push(hist.tipo_lancamento);
        }

        if tipo_lancamento == "L" {
            valor_cobrado += hist.valor * multiplicador;
        } else if tipo_lancamento == "B" {
            valor_pago += hist.valor * multiplicador;

            if let Some(ultima_data) = data_ultimo_pagamento {
                // Já tem uma data preenchida
                if ultima_data < hist.data_movimento {
                    data_ultimo_pagamento = Some(hist.data_movimento);
                }
            } else {
                data_ultimo_pagamento = Some(hist.data_movimento);
            }
        }

        valor_multa += hist.valor_multa * multiplicador;
        valor_juros += hist.valor_juros * multiplicador;
        valor_desconto += hist.valor_desconto * multiplicador;
    }

    let mut valor_aberto = valor_cobrado.clone() + valor_multa.clone() + valor_juros.clone()
        - valor_desconto.clone()
        - valor_pago.clone();
    let mut status = "A";

    if valor_cobrado == bigdecimal::BigDecimal::zero() {
        status = "E";

        valor_pago = bigdecimal::BigDecimal::zero();
        valor_multa = bigdecimal::BigDecimal::zero();
        valor_juros = bigdecimal::BigDecimal::zero();
        valor_desconto = bigdecimal::BigDecimal::zero();
        valor_aberto = bigdecimal::BigDecimal::zero();
    } else if valor_aberto <= bigdecimal::BigDecimal::zero() {
        status = "F";
        valor_aberto = bigdecimal::BigDecimal::zero();
    }

    diesel::update(dsl::duplicata_parcelas)
        .filter(dsl::id.eq(id))
        .set((
            dsl::valor_cobrado.eq(valor_cobrado),
            dsl::valor_pago.eq(valor_pago),
            dsl::valor_multa.eq(valor_multa),
            dsl::valor_juros.eq(valor_juros),
            dsl::valor_desconto.eq(valor_desconto),
            dsl::valor_aberto.eq(valor_aberto),
            dsl::status.eq(status),
            dsl::data_ultimo_pagamento.eq(data_ultimo_pagamento),
        ))
        .get_result::<DuplicataParcela>(conn)
}
