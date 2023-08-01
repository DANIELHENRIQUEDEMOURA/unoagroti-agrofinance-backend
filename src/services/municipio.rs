use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::municipios::dsl,
    models::municipio::{Municipio, NovoMunicipio},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    municipio: NovoMunicipio,
) -> QueryResult<Municipio> {
    diesel::insert_into(dsl::municipios)
        .values(municipio)
        .get_result::<Municipio>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Municipio> {
    dsl::municipios
        .filter(dsl::id.eq(id))
        .get_result::<Municipio>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    municipio: Municipio,
) -> QueryResult<Municipio> {
    diesel::update(dsl::municipios)
        .filter(dsl::id.eq(municipio.id))
        .set((
            dsl::estado_id.eq(municipio.estado_id),
            dsl::nome.eq(municipio.nome),
            dsl::codigo_ibge.eq(municipio.codigo_ibge),
        ))
        .get_result::<Municipio>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Municipio> {
    diesel::delete(dsl::municipios)
        .filter(dsl::id.eq(id))
        .get_result::<Municipio>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Municipio>> {
    dsl::municipios.get_results::<Municipio>(conn)
}
