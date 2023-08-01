use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::lancamento_financeiros::dsl,
    models::lancamento_financeiro::{LancamentoFinanceiro, NovoLancamentoFinanceiro},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    lancamento_financeiro: NovoLancamentoFinanceiro,
) -> QueryResult<LancamentoFinanceiro> {
    diesel::insert_into(dsl::lancamento_financeiros)
        .values(lancamento_financeiro)
        .get_result::<LancamentoFinanceiro>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<LancamentoFinanceiro> {
    dsl::lancamento_financeiros
        .filter(dsl::id.eq(id))
        .get_result::<LancamentoFinanceiro>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    lancamento_financeiro: LancamentoFinanceiro,
) -> QueryResult<LancamentoFinanceiro> {
    diesel::update(dsl::lancamento_financeiros)
        .filter(dsl::id.eq(lancamento_financeiro.id))
        .set((
            dsl::entidade_id.eq(lancamento_financeiro.entidade_id),
            dsl::forma_pagamento_id.eq(lancamento_financeiro.forma_pagamento_id),
            dsl::conta_id.eq(lancamento_financeiro.conta_id),
            dsl::historico_id.eq(lancamento_financeiro.historico_id),
            dsl::centro_custo_id.eq(lancamento_financeiro.centro_custo_id),
            dsl::duplicata_detalhe_id.eq(lancamento_financeiro.duplicata_detalhe_id),
            dsl::valor.eq(lancamento_financeiro.valor),
            dsl::sinal.eq(lancamento_financeiro.sinal),
        ))
        .get_result::<LancamentoFinanceiro>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<LancamentoFinanceiro> {
    diesel::delete(dsl::lancamento_financeiros)
        .filter(dsl::id.eq(id))
        .get_result::<LancamentoFinanceiro>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<LancamentoFinanceiro>> {
    dsl::lancamento_financeiros.get_results::<LancamentoFinanceiro>(conn)
}
