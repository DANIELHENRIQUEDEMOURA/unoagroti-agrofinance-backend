use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::safra_uso_produtos::dsl,
    models::safra_uso_produto::{NovoSafraUsoProduto, SafraUsoProduto},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    safra_uso_produto: NovoSafraUsoProduto,
) -> QueryResult<SafraUsoProduto> {
    diesel::insert_into(dsl::safra_uso_produtos)
        .values(safra_uso_produto)
        .get_result::<SafraUsoProduto>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<SafraUsoProduto> {
    dsl::safra_uso_produtos
        .filter(dsl::id.eq(id))
        .get_result::<SafraUsoProduto>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    safra_uso_produto: SafraUsoProduto,
) -> QueryResult<SafraUsoProduto> {
    diesel::update(dsl::safra_uso_produtos)
        .filter(dsl::id.eq(safra_uso_produto.id))
        .set((
            dsl::safra_id.eq(safra_uso_produto.safra_id),
            dsl::produto_forma_aplicacao_id.eq(safra_uso_produto.produto_forma_aplicacao_id),
            dsl::lancamento_baixa_estoque_id.eq(safra_uso_produto.lancamento_baixa_estoque_id),
            dsl::descricao.eq(safra_uso_produto.descricao),
            dsl::quantidade.eq(safra_uso_produto.quantidade),
            dsl::data.eq(safra_uso_produto.data),
        ))
        .get_result::<SafraUsoProduto>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<SafraUsoProduto> {
    diesel::delete(dsl::safra_uso_produtos)
        .filter(dsl::id.eq(id))
        .get_result::<SafraUsoProduto>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<SafraUsoProduto>> {
    dsl::safra_uso_produtos.get_results::<SafraUsoProduto>(conn)
}
