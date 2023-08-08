use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::moedas::dsl,
    models::moeda::{Moeda, NovaMoeda},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    moeda: NovaMoeda,
) -> QueryResult<Moeda> {
    diesel::insert_into(dsl::moedas)
        .values(moeda)
        .get_result::<Moeda>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Moeda> {
    dsl::moedas.filter(dsl::id.eq(id)).get_result::<Moeda>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    moeda: Moeda,
) -> QueryResult<Moeda> {
    diesel::update(dsl::moedas)
        .filter(dsl::id.eq(moeda.id))
        .set((
            dsl::nome.eq(moeda.nome),
            dsl::nome_plural.eq(moeda.nome_plural),
            dsl::sigla.eq(moeda.sigla),
        ))
        .get_result::<Moeda>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Moeda> {
    diesel::delete(dsl::moedas)
        .filter(dsl::id.eq(id))
        .get_result::<Moeda>(conn)
}

pub fn pegar_pela_sigla(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    sigla: String,
) -> QueryResult<Moeda> {
    dsl::moedas
        .filter(dsl::sigla.eq(sigla))
        .get_result::<Moeda>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Moeda>> {
    dsl::moedas.get_results::<Moeda>(conn)
}
