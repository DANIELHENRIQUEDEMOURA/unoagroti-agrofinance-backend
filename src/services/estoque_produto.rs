use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::estoque_produtos::dsl,
    models::estoque_produto::{EstoqueProduto, InfoNovaSaidaProdutoEstoque, NovoEstoqueProduto},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    estoque_produto: NovoEstoqueProduto,
) -> QueryResult<EstoqueProduto> {
    diesel::insert_into(dsl::estoque_produtos)
        .values(estoque_produto)
        .get_result::<EstoqueProduto>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<EstoqueProduto> {
    dsl::estoque_produtos
        .filter(dsl::id.eq(id))
        .get_result::<EstoqueProduto>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    estoque_produto: EstoqueProduto,
) -> QueryResult<EstoqueProduto> {
    diesel::update(dsl::estoque_produtos)
        .filter(dsl::id.eq(estoque_produto.id))
        .set((
            dsl::duplicata_detalhe_id.eq(estoque_produto.duplicata_detalhe_id),
            dsl::estoque_id.eq(estoque_produto.estoque_id),
            dsl::produto_id.eq(estoque_produto.produto_id),
            dsl::quantidade.eq(estoque_produto.quantidade),
            dsl::data.eq(estoque_produto.data),
            dsl::sinal.eq(estoque_produto.sinal),
        ))
        .get_result::<EstoqueProduto>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<EstoqueProduto> {
    diesel::delete(dsl::estoque_produtos)
        .filter(dsl::id.eq(id))
        .get_result::<EstoqueProduto>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<EstoqueProduto>> {
    dsl::estoque_produtos.get_results::<EstoqueProduto>(conn)
}

pub fn lancar_saida(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    estoque: InfoNovaSaidaProdutoEstoque,
) -> QueryResult<EstoqueProduto> {
    criar(
        conn,
        NovoEstoqueProduto {
            duplicata_detalhe_id: None,
            estoque_id: estoque.estoque_id,
            produto_id: estoque.produto_id,
            quantidade: estoque.quantidade,
            data: estoque.data,
            sinal: -1,
        },
    )
}
