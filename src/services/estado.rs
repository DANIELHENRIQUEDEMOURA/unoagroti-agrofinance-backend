use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::estados::dsl,
    models::estado::{Estado, NovoEstado},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    estado: NovoEstado,
) -> QueryResult<Estado> {
    diesel::insert_into(dsl::estados)
        .values(estado)
        .get_result::<Estado>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Estado> {
    dsl::estados
        .filter(dsl::id.eq(id))
        .get_result::<Estado>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    estado: Estado,
) -> QueryResult<Estado> {
    diesel::update(dsl::estados)
        .filter(dsl::id.eq(estado.id))
        .set((
            dsl::nome.eq(estado.nome),
            dsl::sigla.eq(estado.sigla),
            dsl::codigo_ibge.eq(estado.codigo_ibge),
        ))
        .get_result::<Estado>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Estado> {
    diesel::delete(dsl::estados)
        .filter(dsl::id.eq(id))
        .get_result::<Estado>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Estado>> {
    dsl::estados.get_results::<Estado>(conn)
}
