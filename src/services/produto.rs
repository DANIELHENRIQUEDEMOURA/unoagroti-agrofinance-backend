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
            dsl::unidade_medida_id.eq(produto.unidade_medida_id),
            dsl::nome.eq(produto.nome),
            dsl::descricao.eq(produto.descricao),
        ))
        .get_result::<Produto>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Produto>> {
    dsl::produtos.order(dsl::nome).get_results::<Produto>(conn)
}

pub fn listar_do_tipo(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    tipo_id: i32,
) -> QueryResult<Vec<Produto>> {
    dsl::produtos
        .filter(dsl::tipo_id.eq(tipo_id))
        .order(dsl::nome)
        .get_results::<Produto>(conn)
}
