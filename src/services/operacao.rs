use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::operacoes::dsl,
    models::operacao::{NovaOperacao, Operacao},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    operacao: NovaOperacao,
) -> QueryResult<Operacao> {
    diesel::insert_into(dsl::operacoes)
        .values(operacao)
        .get_result::<Operacao>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Operacao> {
    dsl::operacoes
        .filter(dsl::id.eq(id))
        .get_result::<Operacao>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    operacao: Operacao,
) -> QueryResult<Operacao> {
    diesel::update(dsl::operacoes)
        .filter(dsl::id.eq(operacao.id))
        .set((
            dsl::operacao_origem_id.eq(operacao.operacao_origem_id),
            dsl::entidade_id.eq(operacao.entidade_id),
            dsl::forma_gerar_numeracao_id.eq(operacao.forma_gerar_numeracao_id),
            dsl::nome.eq(operacao.nome),
            dsl::integrar_financeiro.eq(operacao.integrar_financeiro),
            dsl::invisivel.eq(operacao.invisivel),
            dsl::gerar_historico.eq(operacao.gerar_historico),
        ))
        .get_result::<Operacao>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Operacao> {
    diesel::delete(dsl::operacoes)
        .filter(dsl::id.eq(id))
        .get_result::<Operacao>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Operacao>> {
    dsl::operacoes.get_results::<Operacao>(conn)
}
