use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::duplicata_parcela_hists::dsl,
    models::duplicata_parcela_hist::{DuplicataParcelaHist, NovaDuplicataParcelaHist},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_parcela_hist: NovaDuplicataParcelaHist,
) -> QueryResult<DuplicataParcelaHist> {
    diesel::insert_into(dsl::duplicata_parcela_hists)
        .values(duplicata_parcela_hist)
        .get_result::<DuplicataParcelaHist>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataParcelaHist> {
    dsl::duplicata_parcela_hists
        .filter(dsl::id.eq(id))
        .get_result::<DuplicataParcelaHist>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_parcela_hist: DuplicataParcelaHist,
) -> QueryResult<DuplicataParcelaHist> {
    diesel::update(dsl::duplicata_parcela_hists)
        .filter(dsl::id.eq(duplicata_parcela_hist.id))
        .set((
            dsl::duplicata_parcela_id.eq(duplicata_parcela_hist.duplicata_parcela_id),
            dsl::usuario_id.eq(duplicata_parcela_hist.usuario_id),
            dsl::valor_cobrado.eq(duplicata_parcela_hist.valor_cobrado),
            dsl::valor_pago.eq(duplicata_parcela_hist.valor_pago),
            dsl::valor_multa.eq(duplicata_parcela_hist.valor_multa),
            dsl::valor_juros.eq(duplicata_parcela_hist.valor_juros),
            dsl::valor_desconto.eq(duplicata_parcela_hist.valor_desconto),
            dsl::status.eq(duplicata_parcela_hist.status),
            dsl::tipo_lancamento.eq(duplicata_parcela_hist.tipo_lancamento),
            dsl::sinal.eq(duplicata_parcela_hist.sinal),
            dsl::detalhes.eq(duplicata_parcela_hist.detalhes),
            dsl::data_movimento.eq(duplicata_parcela_hist.data_movimento),
        ))
        .get_result::<DuplicataParcelaHist>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataParcelaHist> {
    diesel::delete(dsl::duplicata_parcela_hists)
        .filter(dsl::id.eq(id))
        .get_result::<DuplicataParcelaHist>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<DuplicataParcelaHist>> {
    dsl::duplicata_parcela_hists.get_results::<DuplicataParcelaHist>(conn)
}
