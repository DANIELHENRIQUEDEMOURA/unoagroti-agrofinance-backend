use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::centro_custos::dsl,
    models::centro_custo::{CentroCusto, NovoCentroCusto},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    centro_custo: NovoCentroCusto,
) -> QueryResult<CentroCusto> {
    diesel::insert_into(dsl::centro_custos)
        .values(centro_custo)
        .get_result::<CentroCusto>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<CentroCusto> {
    dsl::centro_custos
        .filter(dsl::id.eq(id))
        .get_result::<CentroCusto>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    centro_custo: CentroCusto,
) -> QueryResult<CentroCusto> {
    diesel::update(dsl::centro_custos)
        .filter(dsl::id.eq(centro_custo.id))
        .set((
            dsl::entidade_id.eq(centro_custo.entidade_id),
            dsl::centro_custo_id.eq(centro_custo.centro_custo_id),
            dsl::nome.eq(centro_custo.nome),
            dsl::descricao.eq(centro_custo.descricao),
        ))
        .get_result::<CentroCusto>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<CentroCusto> {
    diesel::delete(dsl::centro_custos)
        .filter(dsl::id.eq(id))
        .get_result::<CentroCusto>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<CentroCusto>> {
    dsl::centro_custos.get_results::<CentroCusto>(conn)
}

pub fn listar_da_entidade(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
) -> QueryResult<Vec<CentroCusto>> {
    dsl::centro_custos
        .filter(dsl::entidade_id.eq(entidade_id))
        .get_results::<CentroCusto>(conn)
}
