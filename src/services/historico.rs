use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::historicos::dsl,
    models::historico::{Historico, NovoHistorico},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    historico: NovoHistorico,
) -> QueryResult<Historico> {
    diesel::insert_into(dsl::historicos)
        .values(historico)
        .get_result::<Historico>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Historico> {
    dsl::historicos
        .filter(dsl::id.eq(id))
        .get_result::<Historico>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    historico: Historico,
) -> QueryResult<Historico> {
    diesel::update(dsl::historicos)
        .filter(dsl::id.eq(historico.id))
        .set((
            dsl::entidade_id.eq(historico.entidade_id),
            dsl::nome.eq(historico.nome),
            dsl::nome_sucinto.eq(historico.nome_sucinto),
            dsl::bancario.eq(historico.bancario),
        ))
        .get_result::<Historico>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Historico> {
    diesel::delete(dsl::historicos)
        .filter(dsl::id.eq(id))
        .get_result::<Historico>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Historico>> {
    dsl::historicos.get_results::<Historico>(conn)
}
