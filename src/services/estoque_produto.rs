use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::estoque_produtos::dsl,
    db::schema::estoques::dsl as dsl_estoques,
    db::schema::produtos::dsl as dsl_produtos,
    models::estoque_produto::{EstoqueProduto, EstoqueProdutoFE, NovoEstoqueProduto},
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

pub fn pegar_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<EstoqueProdutoFE> {
    dsl::estoque_produtos
        .inner_join(dsl_estoques::estoques)
        .inner_join(dsl_produtos::produtos)
        .select((
            dsl::id,
            dsl::estoque_id,
            dsl_estoques::nome,
            dsl::produto_id,
            dsl_produtos::nome,
            dsl::quantidade,
            dsl::data,
            dsl::sinal,
            dsl::lancamento_manual,
        ))
        .filter(dsl::id.eq(id))
        .order(dsl::data.desc())
        .get_result::<EstoqueProdutoFE>(conn)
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
            dsl::lancamento_manual.eq(estoque_produto.lancamento_manual),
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

pub fn listar_fe_no_estoque_id(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    estoque_id: i32,
) -> QueryResult<Vec<EstoqueProdutoFE>> {
    dsl::estoque_produtos
        .inner_join(dsl_estoques::estoques)
        .inner_join(dsl_produtos::produtos)
        .select((
            dsl::id,
            dsl::estoque_id,
            dsl_estoques::nome,
            dsl::produto_id,
            dsl_produtos::nome,
            dsl::quantidade,
            dsl::data,
            dsl::sinal,
            dsl::lancamento_manual,
        ))
        .filter(dsl::estoque_id.eq(estoque_id))
        .order(dsl::data.desc())
        .get_results::<EstoqueProdutoFE>(conn)
}
