use std::borrow::BorrowMut;

use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::estados::dsl as dsl_estados,
    db::schema::municipios::dsl,
    models::municipio::{Municipio, MunicipioFE, NovoMunicipio},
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
        ))
        .get_result::<Municipio>(conn)
}

pub fn listar_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    filtro_estado_nome: Option<String>,
    filtro_nome: Option<String>,
) -> QueryResult<Vec<MunicipioFE>> {
    let mut query = dsl::municipios
        .inner_join(dsl_estados::estados)
        .select((dsl::id, dsl::estado_id, dsl_estados::sigla, dsl::nome))
        .order((dsl::estado_id, dsl::nome))
        .into_boxed();

    if let Some(filtro) = filtro_estado_nome {
        query = query.filter(dsl_estados::sigla.eq(filtro));
    }

    if let Some(filtro) = filtro_nome {
        query = query.filter(dsl::nome.ilike(filtro));
    }

    query.get_results::<MunicipioFE>(conn)
}
