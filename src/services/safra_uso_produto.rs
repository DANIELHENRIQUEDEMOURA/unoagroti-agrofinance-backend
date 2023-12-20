use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::estoque_produtos::dsl as dsl_estoque_produtos,
    db::schema::estoques::dsl as dsl_estoques,
    db::schema::produtos::dsl as dsl_produtos,
    db::schema::safra_uso_produtos::dsl,
    models::safra_uso_produto::{
        NovoSafraUsoProduto, SafraUsoProduto, SafraUsoProdutoContagemPorPraticaAgricola,
        SafraUsoProdutoFE,
    },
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

pub fn pegar_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<SafraUsoProdutoFE> {
    dsl::safra_uso_produtos
        .inner_join(
            dsl_estoque_produtos::estoque_produtos
                .inner_join(dsl_produtos::produtos)
                .inner_join(dsl_estoques::estoques),
        )
        .filter(dsl::id.eq(id))
        .select((
            dsl::id,                          // id
            dsl_estoque_produtos::produto_id, // produto_id
            dsl_produtos::nome,               // produto
            dsl_estoques::id,                 // estoque_id
            dsl_estoques::nome,               // estoque
            dsl_estoque_produtos::quantidade, // quantidade
            dsl_estoque_produtos::data,       // data
        ))
        .get_result::<SafraUsoProdutoFE>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    safra_uso_produto: SafraUsoProduto,
) -> QueryResult<SafraUsoProduto> {
    diesel::update(dsl::safra_uso_produtos)
        .filter(dsl::id.eq(safra_uso_produto.id))
        .set((
            dsl::safra_id.eq(safra_uso_produto.safra_id),
            dsl::pratica_agricola_id.eq(safra_uso_produto.pratica_agricola_id),
            dsl::lancamento_baixa_estoque_id.eq(safra_uso_produto.lancamento_baixa_estoque_id),
            dsl::descricao.eq(safra_uso_produto.descricao),
        ))
        .get_result::<SafraUsoProduto>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<SafraUsoProduto> {
    let uso_produto = crate::match_ok_return_err!(diesel::delete(dsl::safra_uso_produtos)
        .filter(dsl::id.eq(id))
        .get_result::<SafraUsoProduto>(conn));

    let _ = crate::match_ok_return_err!(crate::services::estoque_produto::deletar(
        conn,
        uso_produto.lancamento_baixa_estoque_id
    ));

    Ok(uso_produto)
}

pub fn listar_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    safra_id: i32,
    pratica_agricola_id: i32,
) -> QueryResult<Vec<SafraUsoProdutoFE>> {
    dsl::safra_uso_produtos
        .inner_join(
            dsl_estoque_produtos::estoque_produtos
                .inner_join(dsl_produtos::produtos)
                .inner_join(dsl_estoques::estoques),
        )
        .filter(dsl::safra_id.eq(safra_id))
        .filter(dsl::pratica_agricola_id.eq(pratica_agricola_id))
        .select((
            dsl::id,                          // id
            dsl_estoque_produtos::produto_id, // produto_id
            dsl_produtos::nome,               // produto
            dsl_estoques::id,                 // estoque_id
            dsl_estoques::nome,               // estoque
            dsl_estoque_produtos::quantidade, // quantidade
            dsl_estoque_produtos::data,       // data
        ))
        .order((dsl_estoque_produtos::data.desc(), dsl_estoque_produtos::id.desc()))
        .get_results::<SafraUsoProdutoFE>(conn)
}

pub fn contagem_por_pratica_agricola(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    safra_id: i32,
) -> QueryResult<Vec<SafraUsoProdutoContagemPorPraticaAgricola>> {
    dsl::safra_uso_produtos
        .filter(dsl::safra_id.eq(safra_id))
        .group_by(dsl::pratica_agricola_id)
        .select((dsl::pratica_agricola_id, diesel::dsl::count(dsl::id)))
        .get_results::<SafraUsoProdutoContagemPorPraticaAgricola>(conn)
}
