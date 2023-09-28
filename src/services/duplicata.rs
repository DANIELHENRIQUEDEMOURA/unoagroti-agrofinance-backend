use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::duplicatas::dsl,
    models::duplicata::{Duplicata, NovaDuplicata},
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
