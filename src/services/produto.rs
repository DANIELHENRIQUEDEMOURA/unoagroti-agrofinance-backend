use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::produtos::dsl,
    models::produto::{NovoProduto, Produto},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto: NovoProduto,
) -> QueryResult<Produto> {
    diesel::insert_into(dsl::produtos)
        .values(produto)
        .get_result::<Produto>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Produto> {
    dsl::produtos
        .filter(dsl::id.eq(id))
        .get_result::<Produto>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto: Produto,
) -> QueryResult<Produto> {
    diesel::update(dsl::produtos)
        .filter(dsl::id.eq(produto.id))
        .set((
            dsl::tipo_id.eq(produto.tipo_id),
            dsl::nome.eq(produto.nome),
            dsl::descricao.eq(produto.descricao),
            dsl::quantidade.eq(produto.quantidade),
            dsl::unidade_medida.eq(produto.unidade_medida),
        ))
        .get_result::<Produto>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Produto> {
    diesel::delete(dsl::produtos)
        .filter(dsl::id.eq(id))
        .get_result::<Produto>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Produto>> {
    dsl::produtos.get_results::<Produto>(conn)
}
