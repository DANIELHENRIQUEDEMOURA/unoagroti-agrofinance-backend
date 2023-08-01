use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::operacao_variacoes::dsl,
    models::operacao_variacao::{NovaOperacaoVariacao, OperacaoVariacao},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    operacao_variacao: NovaOperacaoVariacao,
) -> QueryResult<OperacaoVariacao> {
    diesel::insert_into(dsl::operacao_variacoes)
        .values(operacao_variacao)
        .get_result::<OperacaoVariacao>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    operacao_variacao: OperacaoVariacao,
) -> QueryResult<OperacaoVariacao> {
    diesel::delete(dsl::operacao_variacoes)
        .filter(dsl::entidade_id.eq(operacao_variacao.entidade_id))
        .filter(dsl::operacao_passiva_id.eq(operacao_variacao.operacao_passiva_id))
        .filter(dsl::operacao_ativa_id.eq(operacao_variacao.operacao_ativa_id))
        .get_result::<OperacaoVariacao>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<OperacaoVariacao>> {
    dsl::operacao_variacoes.get_results::<OperacaoVariacao>(conn)
}
