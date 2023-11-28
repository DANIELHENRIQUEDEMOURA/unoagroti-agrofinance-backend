use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::duplicata_detalhes::dsl,
    models::duplicata_detalhe::{DuplicataDetalhe, NovoDuplicataDetalhe},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_detalhe: NovoDuplicataDetalhe,
) -> QueryResult<DuplicataDetalhe> {
    diesel::insert_into(dsl::duplicata_detalhes)
        .values(duplicata_detalhe)
        .get_result::<DuplicataDetalhe>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataDetalhe> {
    dsl::duplicata_detalhes
        .filter(dsl::id.eq(id))
        .get_result::<DuplicataDetalhe>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_detalhe: DuplicataDetalhe,
) -> QueryResult<DuplicataDetalhe> {
    diesel::update(dsl::duplicata_detalhes)
        .filter(dsl::id.eq(duplicata_detalhe.id))
        .set((
            dsl::duplicata_id.eq(duplicata_detalhe.duplicata_id),
            dsl::produto_id.eq(duplicata_detalhe.produto_id),
        ))
        .get_result::<DuplicataDetalhe>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataDetalhe> {
    diesel::delete(dsl::duplicata_detalhes)
        .filter(dsl::id.eq(id))
        .get_result::<DuplicataDetalhe>(conn)
}

pub fn tem_lancado_envolvendo_produto(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto_id: i32,
) -> bool {
    diesel::dsl::select(diesel::dsl::exists(
        dsl::duplicata_detalhes.filter(dsl::produto_id.eq(produto_id)),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false)
}

pub fn listar_da_duplicata(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_id: i32,
) -> QueryResult<Vec<DuplicataDetalhe>> {
    dsl::duplicata_detalhes
        .filter(dsl::duplicata_id.eq(duplicata_id))
        .get_results::<DuplicataDetalhe>(conn)
}
