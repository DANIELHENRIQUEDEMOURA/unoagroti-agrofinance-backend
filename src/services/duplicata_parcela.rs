use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::centro_custos::dsl as dsl_centro_custos,
    db::schema::duplicata_parcelas::dsl,
    db::schema::duplicatas::dsl as dsl_duplicatas,
    db::schema::pessoas::dsl as dsl_pessoas,
    models::duplicata_parcela::{DuplicataParcela, DuplicataParcelaFE, NovaDuplicataParcela},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_parcela: NovaDuplicataParcela,
) -> QueryResult<DuplicataParcela> {
    diesel::insert_into(dsl::duplicata_parcelas)
        .values(duplicata_parcela)
        .get_result::<DuplicataParcela>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataParcela> {
    dsl::duplicata_parcelas
        .filter(dsl::id.eq(id))
        .get_result::<DuplicataParcela>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplicata_parcela: DuplicataParcela,
) -> QueryResult<DuplicataParcela> {
    diesel::update(dsl::duplicata_parcelas)
        .filter(dsl::id.eq(duplicata_parcela.id))
        .set((
            dsl::duplicata_id.eq(duplicata_parcela.duplicata_id),
            dsl::data_vencimento.eq(duplicata_parcela.data_vencimento),
            dsl::numero_parcela.eq(duplicata_parcela.numero_parcela),
            dsl::valor_cobrado.eq(duplicata_parcela.valor_cobrado),
            dsl::valor_pago.eq(duplicata_parcela.valor_pago),
            dsl::valor_multa.eq(duplicata_parcela.valor_multa),
            dsl::valor_juros.eq(duplicata_parcela.valor_juros),
            dsl::valor_desconto.eq(duplicata_parcela.valor_desconto),
            dsl::valor_aberto.eq(duplicata_parcela.valor_aberto),
            dsl::status.eq(duplicata_parcela.status),
        ))
        .get_result::<DuplicataParcela>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<DuplicataParcela> {
    diesel::delete(dsl::duplicata_parcelas)
        .filter(dsl::id.eq(id))
        .get_result::<DuplicataParcela>(conn)
}

pub fn listar_fe_da_entidade(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
) -> QueryResult<Vec<DuplicataParcelaFE>> {
    dsl::duplicata_parcelas
        .inner_join(
            dsl_duplicatas::duplicatas
                .inner_join(dsl_pessoas::pessoas)
                .inner_join(dsl_centro_custos::centro_custos),
        )
        .select((
            dsl::id,                         // id
            dsl_centro_custos::nome,         // centro_custo
            dsl_pessoas::nome,               // pessoa
            dsl_duplicatas::data_lancamento, // data_lancamento
            dsl::data_vencimento,            // data_vencimento
            dsl::valor_cobrado,              // valor_cobrado
            dsl::valor_aberto,               // valor_aberto
            dsl::status,                     // status
        ))
        .filter(dsl_duplicatas::entidade_id.eq(entidade_id))
        .get_results::<DuplicataParcelaFE>(conn)
}
