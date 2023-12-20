use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::estados::dsl as dsl_estados,
    db::schema::municipios::dsl,
    models::municipio::{Municipio, MunicipioFE, NovoMunicipio},
    types::{PaginateData, PaginateResult},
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
    pagination: actix_web_pagination::Pagination,
    filtro_estado_nome: Option<String>,
    filtro_nome: Option<String>,
) -> PaginateResult<Vec<MunicipioFE>> {
    macro_rules! monta_query {
        ($filtro_estado_nome:expr, $filtro_nome:expr) => {{
            let mut query = dsl::municipios
                .inner_join(dsl_estados::estados)
                .into_boxed();

            if let Some(ref filtro) = filtro_estado_nome {
                query = query.filter(dsl_estados::sigla.eq(filtro));
            }

            if let Some(ref filtro) = filtro_nome {
                query = query.filter(dsl::nome.ilike(format!("%{}%", filtro)));
            }

            query
        }};
    }

    let query = monta_query!(filtro_estado_nome, filtro_nome);
    let dados = query
        .select((dsl::id, dsl::estado_id, dsl_estados::sigla, dsl::nome))
        .order((dsl::estado_id, dsl::nome))
        .limit(pagination.per_page().into())
        .offset((pagination.page() * pagination.per_page()).into())
        .get_results::<MunicipioFE>(conn);

    let dados = crate::match_ok_return_err!(dados);

    let query = monta_query!(filtro_estado_nome, filtro_nome);
    let total_registros = query.count().get_result::<i64>(conn);
    let total_registros = crate::match_ok_return_err!(total_registros);

    Ok(PaginateData {
        dados,
        total_registros,
    })
}
