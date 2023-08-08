use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::duplicata_detalhe_hists::dsl,
    models::duplicata_detalhe_hist::{DuplicataDetalheHist, NovaDuplicataDetalheHist},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_detalhe_hist: NovaDuplicataDetalheHist,
) -> QueryResult<DuplicataDetalheHist> {
    diesel::insert_into(dsl::duplicata_detalhe_hists)
        .values(duplicata_detalhe_hist)
        .get_result::<DuplicataDetalheHist>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataDetalheHist> {
    dsl::duplicata_detalhe_hists
        .filter(dsl::id.eq(id))
        .get_result::<DuplicataDetalheHist>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_detalhe_hist: DuplicataDetalheHist,
) -> QueryResult<DuplicataDetalheHist> {
    diesel::update(dsl::duplicata_detalhe_hists)
        .filter(dsl::id.eq(duplicata_detalhe_hist.id))
        .set((
            dsl::duplicata_detalhe_id.eq(duplicata_detalhe_hist.duplicata_detalhe_id),
            dsl::caixa_id.eq(duplicata_detalhe_hist.caixa_id),
            dsl::usuario_id.eq(duplicata_detalhe_hist.usuario_id),
            dsl::valor_pago.eq(duplicata_detalhe_hist.valor_pago),
            dsl::valor_multa.eq(duplicata_detalhe_hist.valor_multa),
            dsl::valor_juros.eq(duplicata_detalhe_hist.valor_juros),
            dsl::valor_desconto.eq(duplicata_detalhe_hist.valor_desconto),
            dsl::sinal.eq(duplicata_detalhe_hist.sinal),
            dsl::detalhes.eq(duplicata_detalhe_hist.detalhes),
            dsl::data_movimento.eq(duplicata_detalhe_hist.data_movimento),
        ))
        .get_result::<DuplicataDetalheHist>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataDetalheHist> {
    diesel::delete(dsl::duplicata_detalhe_hists)
        .filter(dsl::id.eq(id))
        .get_result::<DuplicataDetalheHist>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<DuplicataDetalheHist>> {
    dsl::duplicata_detalhe_hists.get_results::<DuplicataDetalheHist>(conn)
}
