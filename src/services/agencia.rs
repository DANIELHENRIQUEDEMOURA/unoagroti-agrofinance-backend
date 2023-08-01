use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::agencias::dsl,
    models::agencia::{Agencia, NovaAgencia},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    agencia: NovaAgencia,
) -> QueryResult<Agencia> {
    diesel::insert_into(dsl::agencias)
        .values(agencia)
        .get_result::<Agencia>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Agencia> {
    dsl::agencias
        .filter(dsl::id.eq(id))
        .get_result::<Agencia>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    agencia: Agencia,
) -> QueryResult<Agencia> {
    diesel::update(dsl::agencias)
        .filter(dsl::id.eq(agencia.id))
        .set((
            dsl::banco_id.eq(agencia.banco_id),
            dsl::codigo.eq(agencia.codigo),
            dsl::digito.eq(agencia.digito),
        ))
        .get_result::<Agencia>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Agencia> {
    diesel::delete(dsl::agencias)
        .filter(dsl::id.eq(id))
        .get_result::<Agencia>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    banco_id: i32,
) -> QueryResult<Vec<Agencia>> {
    dsl::agencias
        .filter(dsl::banco_id.eq(banco_id))
        .get_results::<Agencia>(conn)
}
