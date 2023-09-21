use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::produto_valores::dsl,
    models::produto_valor::{NovoProdutoValor, ProdutoValor},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto_valor: NovoProdutoValor,
) -> QueryResult<ProdutoValor> {
    diesel::insert_into(dsl::produto_valores)
        .values(produto_valor)
        .get_result::<ProdutoValor>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<ProdutoValor> {
    dsl::produto_valores
        .filter(dsl::id.eq(id))
        .get_result::<ProdutoValor>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto_valor: ProdutoValor,
) -> QueryResult<ProdutoValor> {
    diesel::update(dsl::produto_valores)
        .filter(dsl::id.eq(produto_valor.id))
        .set((
            dsl::usuario_id.eq(produto_valor.usuario_id),
            dsl::produto_id.eq(produto_valor.produto_id),
            dsl::cliente_id.eq(produto_valor.cliente_id),
            dsl::fornecedor_id.eq(produto_valor.fornecedor_id),
            dsl::valor.eq(produto_valor.valor),
            dsl::data.eq(produto_valor.data),
        ))
        .get_result::<ProdutoValor>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<ProdutoValor> {
    diesel::delete(dsl::produto_valores)
        .filter(dsl::id.eq(id))
        .get_result::<ProdutoValor>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto_id: i32,
) -> QueryResult<Vec<ProdutoValor>> {
    dsl::produto_valores
        .order((dsl::data.desc(), dsl::valor))
        .filter(dsl::produto_id.eq(produto_id))
        .get_results::<ProdutoValor>(conn)
}
