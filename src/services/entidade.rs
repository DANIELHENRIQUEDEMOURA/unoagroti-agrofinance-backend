use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::entidades::dsl,
    models::entidade::{Entidade, NovaEntidade},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade: NovaEntidade,
) -> QueryResult<Entidade> {
    diesel::insert_into(dsl::entidades)
        .values(entidade)
        .get_result::<Entidade>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Entidade> {
    dsl::entidades
        .filter(dsl::id.eq(id))
        .get_result::<Entidade>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade: Entidade,
) -> QueryResult<Entidade> {
    diesel::update(dsl::entidades)
        .filter(dsl::id.eq(entidade.id))
        .set((dsl::pessoa_id.eq(entidade.pessoa_id),))
        .get_result::<Entidade>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Entidade> {
    diesel::delete(dsl::entidades)
        .filter(dsl::id.eq(id))
        .get_result::<Entidade>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Entidade>> {
    dsl::entidades.get_results::<Entidade>(conn)
}
