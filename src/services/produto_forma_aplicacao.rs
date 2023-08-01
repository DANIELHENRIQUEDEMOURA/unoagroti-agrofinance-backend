use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::produto_forma_aplicacoes::dsl,
    models::produto_forma_aplicacao::{NovoProdutoFormaAplicacao, ProdutoFormaAplicacao},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto_forma_aplicacao: NovoProdutoFormaAplicacao,
) -> QueryResult<ProdutoFormaAplicacao> {
    diesel::insert_into(dsl::produto_forma_aplicacoes)
        .values(produto_forma_aplicacao)
        .get_result::<ProdutoFormaAplicacao>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<ProdutoFormaAplicacao> {
    dsl::produto_forma_aplicacoes
        .filter(dsl::id.eq(id))
        .get_result::<ProdutoFormaAplicacao>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto_forma_aplicacao: ProdutoFormaAplicacao,
) -> QueryResult<ProdutoFormaAplicacao> {
    diesel::update(dsl::produto_forma_aplicacoes)
        .filter(dsl::id.eq(produto_forma_aplicacao.id))
        .set((
            dsl::produto_id.eq(produto_forma_aplicacao.produto_id),
            dsl::quantidade.eq(produto_forma_aplicacao.quantidade),
            dsl::unidade_medida.eq(produto_forma_aplicacao.unidade_medida),
            dsl::quantidade_por.eq(produto_forma_aplicacao.quantidade_por),
            dsl::unidade_medida_por.eq(produto_forma_aplicacao.unidade_medida_por),
        ))
        .get_result::<ProdutoFormaAplicacao>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<ProdutoFormaAplicacao> {
    diesel::delete(dsl::produto_forma_aplicacoes)
        .filter(dsl::id.eq(id))
        .get_result::<ProdutoFormaAplicacao>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<ProdutoFormaAplicacao>> {
    dsl::produto_forma_aplicacoes.get_results::<ProdutoFormaAplicacao>(conn)
}
