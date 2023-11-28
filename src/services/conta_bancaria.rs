use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::conta_bancarias::dsl,
    models::conta_bancaria::{ContaBancaria, NovaContaBancaria},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    conta_bancaria: NovaContaBancaria,
) -> QueryResult<ContaBancaria> {
    diesel::insert_into(dsl::conta_bancarias)
        .values(conta_bancaria)
        .get_result::<ContaBancaria>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<ContaBancaria> {
    dsl::conta_bancarias
        .filter(dsl::id.eq(id))
        .get_result::<ContaBancaria>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    conta_bancaria: ContaBancaria,
) -> QueryResult<ContaBancaria> {
    diesel::update(dsl::conta_bancarias)
        .filter(dsl::id.eq(conta_bancaria.id))
        .set((
            dsl::entidade_id.eq(conta_bancaria.entidade_id),
            dsl::conta_id.eq(conta_bancaria.conta_id),
            dsl::agencia_id.eq(conta_bancaria.agencia_id),
            dsl::numero.eq(conta_bancaria.numero),
            dsl::digito.eq(conta_bancaria.digito),
        ))
        .get_result::<ContaBancaria>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<ContaBancaria> {
    diesel::delete(dsl::conta_bancarias)
        .filter(dsl::id.eq(id))
        .get_result::<ContaBancaria>(conn)
}

pub fn tem_lancamento_envolvenco_conta(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    conta_id: i32,
) -> bool {
    diesel::dsl::select(diesel::dsl::exists(
        dsl::conta_bancarias.filter(dsl::conta_id.eq(conta_id)),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<ContaBancaria>> {
    dsl::conta_bancarias.get_results::<ContaBancaria>(conn)
}
