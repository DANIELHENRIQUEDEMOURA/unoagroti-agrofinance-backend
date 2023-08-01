use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::caixas::dsl,
    models::caixa::{Caixa, NovaCaixa},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    caixa: NovaCaixa,
) -> QueryResult<Caixa> {
    diesel::insert_into(dsl::caixas)
        .values(caixa)
        .get_result::<Caixa>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Caixa> {
    dsl::caixas.filter(dsl::id.eq(id)).get_result::<Caixa>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    caixa: Caixa,
) -> QueryResult<Caixa> {
    diesel::update(dsl::caixas)
        .filter(dsl::id.eq(caixa.id))
        .set((
            dsl::conta_id.eq(caixa.conta_id),
            dsl::entidade_id.eq(caixa.entidade_id),
            dsl::nome.eq(caixa.nome),
            dsl::data.eq(caixa.data),
        ))
        .get_result::<Caixa>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Caixa> {
    diesel::delete(dsl::caixas)
        .filter(dsl::id.eq(id))
        .get_result::<Caixa>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Caixa>> {
    dsl::caixas.get_results::<Caixa>(conn)
}
