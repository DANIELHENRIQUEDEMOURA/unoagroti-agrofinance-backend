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
            dsl::data_vencimento.eq(duplicata_detalhe.data_vencimento),
            dsl::numero_parcela.eq(duplicata_detalhe.numero_parcela),
            dsl::valor_cobrado.eq(duplicata_detalhe.valor_cobrado),
            dsl::valor_pago.eq(duplicata_detalhe.valor_pago),
            dsl::valor_multa.eq(duplicata_detalhe.valor_multa),
            dsl::valor_juros.eq(duplicata_detalhe.valor_juros),
            dsl::valor_desconto.eq(duplicata_detalhe.valor_desconto),
            dsl::valor_aberto.eq(duplicata_detalhe.valor_aberto),
            dsl::status.eq(duplicata_detalhe.status),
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

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<DuplicataDetalhe>> {
    dsl::duplicata_detalhes.get_results::<DuplicataDetalhe>(conn)
}
