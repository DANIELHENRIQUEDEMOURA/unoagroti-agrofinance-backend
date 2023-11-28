use bigdecimal::Zero;
use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::duplicata_parcelas::dsl as dsl_duplicata_parcelas,
    db::schema::duplicatas::dsl,
    models::{
        duplicata::{Duplicata, NovaDuplicata},
        duplicata_parcela::DuplicataParcela,
    },
};

const STATUS_VALIDOS: [&str; 3] = ["A", "F", "E"];

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata: NovaDuplicata,
) -> QueryResult<Duplicata> {
    diesel::insert_into(dsl::duplicatas)
        .values(duplicata)
        .get_result::<Duplicata>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Duplicata> {
    dsl::duplicatas
        .filter(dsl::id.eq(id))
        .get_result::<Duplicata>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata: Duplicata,
) -> QueryResult<Duplicata> {
    diesel::update(dsl::duplicatas)
        .filter(dsl::id.eq(duplicata.id))
        .set((
            dsl::centro_custo_id.eq(duplicata.centro_custo_id),
            dsl::entidade_id.eq(duplicata.entidade_id),
            dsl::conta_id.eq(duplicata.conta_id),
            dsl::moeda_id.eq(duplicata.moeda_id),
            dsl::pessoa_id.eq(duplicata.pessoa_id),
            dsl::usuario_id.eq(duplicata.usuario_id),
            dsl::numero_parcelas.eq(duplicata.numero_parcelas),
            dsl::numero_parcelas_abertas.eq(duplicata.numero_parcelas_abertas),
            dsl::valor_cobrado.eq(duplicata.valor_cobrado),
            dsl::valor_pago.eq(duplicata.valor_pago),
            dsl::valor_multa.eq(duplicata.valor_multa),
            dsl::valor_juros.eq(duplicata.valor_juros),
            dsl::valor_desconto.eq(duplicata.valor_desconto),
            dsl::valor_aberto.eq(duplicata.valor_aberto),
            dsl::status.eq(duplicata.status),
            dsl::sinal.eq(duplicata.sinal),
            dsl::data_lancamento.eq(duplicata.data_lancamento),
            dsl::data_ultimo_pagamento.eq(duplicata.data_ultimo_pagamento),
        ))
        .get_result::<Duplicata>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Duplicata> {
    diesel::delete(dsl::duplicatas)
        .filter(dsl::id.eq(id))
        .get_result::<Duplicata>(conn)
}

pub fn tem_lancamento_envolvenco_conta(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    conta_id: i32,
) -> bool {
    diesel::dsl::select(diesel::dsl::exists(
        dsl::duplicatas.filter(dsl::conta_id.eq(conta_id)),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Duplicata>> {
    dsl::duplicatas.get_results::<Duplicata>(conn)
}

pub fn listar_da_entidade(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
) -> QueryResult<Vec<Duplicata>> {
    dsl::duplicatas
        .filter(dsl::entidade_id.eq(entidade_id))
        .get_results::<Duplicata>(conn)
}

pub fn atualizar_valores_e_status(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Duplicata> {
    let parcelas = dsl_duplicata_parcelas::duplicata_parcelas
        .filter(dsl_duplicata_parcelas::duplicata_id.eq(id))
        .order(dsl_duplicata_parcelas::id)
        .get_results::<DuplicataParcela>(conn);

    let parcelas = crate::match_ok_return_err!(parcelas);

    let mut numero_parcelas = 0;
    let mut numero_parcelas_abertas = 0;

    let mut valor_cobrado = bigdecimal::BigDecimal::zero();
    let mut valor_pago = bigdecimal::BigDecimal::zero();
    let mut valor_multa = bigdecimal::BigDecimal::zero();
    let mut valor_juros = bigdecimal::BigDecimal::zero();
    let mut valor_desconto = bigdecimal::BigDecimal::zero();
    let mut valor_aberto = bigdecimal::BigDecimal::zero();

    let mut data_ultimo_pagamento: Option<chrono::NaiveDate> = None;

    let mut pagamento_total = true;
    let mut estorno_total = true;

    for parcela in parcelas {
        if parcela.status != "B" {
            pagamento_total = false;

            if parcela.status != "E" {
                numero_parcelas_abertas += 1;
            }
        }
        if parcela.status != "E" {
            estorno_total = false;
            numero_parcelas += 1;
        }

        if parcela.status == "F" {
            if let Some(ultima_data) = data_ultimo_pagamento {
                // Já tem uma data preenchida
                if let Some(nova_data) = parcela.data_ultimo_pagamento {
                    if ultima_data < nova_data {
                        data_ultimo_pagamento = parcela.data_ultimo_pagamento;
                    }
                }
            } else {
                data_ultimo_pagamento = parcela.data_ultimo_pagamento;
            }
        }

        valor_cobrado += parcela.valor_cobrado;
        valor_pago += parcela.valor_pago;
        valor_multa += parcela.valor_multa;
        valor_juros += parcela.valor_juros;
        valor_desconto += parcela.valor_desconto;
        valor_aberto += parcela.valor_aberto;
    }

    let mut status = "A";

    if pagamento_total {
        status = "B";
    } else if estorno_total {
        status = "E";
    }

    diesel::update(dsl::duplicatas)
        .filter(dsl::id.eq(id))
        .set((
            dsl::numero_parcelas.eq(numero_parcelas),
            dsl::numero_parcelas_abertas.eq(numero_parcelas_abertas),
            dsl::valor_cobrado.eq(valor_cobrado),
            dsl::valor_pago.eq(valor_pago),
            dsl::valor_multa.eq(valor_multa),
            dsl::valor_juros.eq(valor_juros),
            dsl::valor_desconto.eq(valor_desconto),
            dsl::valor_aberto.eq(valor_aberto),
            dsl::status.eq(status),
            dsl::data_ultimo_pagamento.eq(data_ultimo_pagamento),
        ))
        .get_result::<Duplicata>(conn)
}
