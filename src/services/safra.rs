use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::fazendas::dsl as dsl_fazendas,
    db::schema::produtos::dsl as dsl_produtos,
    db::schema::safras::dsl,
    db::schema::tipos::dsl as dsl_tipos,
    models::safra::{NovaSafra, Safra, SafraFE},
    types::{PaginateData, PaginateResult},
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

pub fn pegar_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<SafraFE> {
    /*
    select
        s.id,
        pa.nome as periodo_agricola,
        sm.nome as sistema_manejo,
        f.nome as fazenda,
        p.nome as produto_plantado,
        s.talhao,
        s.area_ha,
        s.data_plantio,
        s.data_colheita,
        s.peso_colhido
    from
        safras s
        join tipos pa on pa.id = s.periodo_agricola_id
        join tipos sm on sm.id = s.sistema_manejo_id
        join fazendas f on f.id = s.fazenda_id
        join produtos p on p.id = s.produto_plantado_id
    */

    diesel::sql_function! {
        fn coalesce<T: diesel::sql_types::Foldable> (x: diesel::sql_types::Nullable<T>, y: T) -> T;
    }

    let (periodo_agricola, sistema_manejo) = diesel::alias!(
        crate::db::schema::tipos as periodo_agricola,
        crate::db::schema::tipos as sistema_manejo
    );

    dsl::safras
        .inner_join(
            periodo_agricola.on(periodo_agricola
                .field(dsl_tipos::id)
                .eq(dsl::periodo_agricola_id)),
        )
        .inner_join(
            sistema_manejo.on(sistema_manejo
                .field(dsl_tipos::id)
                .eq(dsl::sistema_manejo_id)),
        )
        .inner_join(dsl_fazendas::fazendas)
        .inner_join(dsl_produtos::produtos)
        .filter(dsl::id.eq(id))
        .select((
            dsl::id,
            periodo_agricola.field(dsl_tipos::id),
            periodo_agricola.field(dsl_tipos::nome),
            sistema_manejo.field(dsl_tipos::id),
            sistema_manejo.field(dsl_tipos::nome),
            dsl_fazendas::id,
            dsl_fazendas::nome,
            dsl_produtos::id,
            dsl_produtos::nome,
            dsl::talhao,
            dsl::area_ha,
            dsl::data_plantio,
            dsl::data_colheita,
            dsl::peso_colhido,
        ))
        .get_result::<SafraFE>(conn)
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
            dsl::peso_colhido.eq(safra.peso_colhido),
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

pub fn tem_safra_plantando_produto(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto_id: i32,
) -> bool {
    diesel::dsl::select(diesel::dsl::exists(
        dsl::safras.filter(dsl::produto_plantado_id.eq(produto_id)),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false)
}

pub fn tem_registro_para_fazenda(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    fazenda_id: i32,
) -> bool {
    diesel::dsl::select(diesel::dsl::exists(
        dsl::safras.filter(dsl::fazenda_id.eq(fazenda_id)),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false)
}

pub fn listar_da_entidade(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
    pagination: actix_web_pagination::Pagination,
    filtro_talhao: Option<String>,
    filtro_data_plantio: Option<chrono::NaiveDate>,
    filtro_data_colheita: Option<chrono::NaiveDate>,
    filtro_peso_colhido: Option<bigdecimal::BigDecimal>,
) -> PaginateResult<Vec<Safra>> {
    macro_rules! monta_query {
        ($filtro_talhao:expr, $filtro_data_plantio:expr, $filtro_data_colheita:expr, $filtro_peso_colhido:expr) => {{
            let mut query = dsl::safras
                .filter(dsl::entidade_id.eq(entidade_id))
                .into_boxed();

            if let Some(ref filtro) = filtro_talhao {
                query = query.filter(dsl::talhao.ilike(format!("%{}%", filtro)));
            }

            if let Some(ref filtro) = filtro_data_plantio {
                query = query.filter(dsl::data_plantio.eq(filtro));
            }

            if let Some(ref filtro) = filtro_data_colheita {
                query = query.filter(dsl::data_colheita.eq(filtro));
            }

            if let Some(ref filtro) = filtro_peso_colhido {
                query = query.filter(dsl::peso_colhido.eq(filtro));
            }

            query
        }};
    }

    let query = monta_query!(
        filtro_talhao,
        filtro_data_plantio,
        filtro_data_colheita,
        filtro_peso_colhido
    );
    let dados = query
        .order((dsl::data_plantio.desc(), dsl::talhao))
        .limit(pagination.per_page().into())
        .offset((pagination.page() * pagination.per_page()).into())
        .get_results::<Safra>(conn);

    let dados = crate::match_ok_return_err!(dados);

    let query = monta_query!(
        filtro_talhao,
        filtro_data_plantio,
        filtro_data_colheita,
        filtro_peso_colhido
    );
    let total_registros = query.count().get_result::<i64>(conn);
    let total_registros = crate::match_ok_return_err!(total_registros);

    Ok(PaginateData {
        dados,
        total_registros,
    })
}
