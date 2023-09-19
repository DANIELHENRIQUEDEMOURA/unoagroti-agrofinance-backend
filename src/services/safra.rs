use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::safras::dsl,
    models::safra::{NovaSafra, Safra},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    safra: NovaSafra,
) -> QueryResult<Safra> {
    diesel::insert_into(dsl::safras)
        .values(safra)
        .get_result::<Safra>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Safra> {
    dsl::safras.filter(dsl::id.eq(id)).get_result::<Safra>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    safra: Safra,
) -> QueryResult<Safra> {
    diesel::update(dsl::safras)
        .filter(dsl::id.eq(safra.id))
        .set((
            dsl::entidade_id.eq(safra.entidade_id),
            dsl::fazenda_id.eq(safra.fazenda_id),
            dsl::sistema_manejo_id.eq(safra.sistema_manejo_id),
            dsl::periodo_agricola_id.eq(safra.periodo_agricola_id),
            dsl::centro_custo_id.eq(safra.centro_custo_id),
            dsl::produto_plantado_id.eq(safra.produto_plantado_id),
            dsl::talhao.eq(safra.talhao),
            dsl::area_ha.eq(safra.area_ha),
            dsl::data_plantio.eq(safra.data_plantio),
            dsl::data_colheita.eq(safra.data_colheita),
        ))
        .get_result::<Safra>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Safra> {
    diesel::delete(dsl::safras)
        .filter(dsl::id.eq(id))
        .get_result::<Safra>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
) -> QueryResult<Vec<Safra>> {
    dsl::safras
        .filter(dsl::entidade_id.eq(entidade_id))
        .get_results::<Safra>(conn)
}
