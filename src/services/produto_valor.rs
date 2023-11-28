use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::produto_valores::dsl,
    match_ok_return_err,
    models::produto_valor::{NovoProdutoValor, ProdutoValor, ProdutoValorMaisRecente},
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
            dsl::cliente_fornecedor_id.eq(produto_valor.cliente_fornecedor_id),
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

pub fn tem_valor_lancado_para_produto(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto_id: i32,
) -> bool {
    diesel::dsl::select(diesel::dsl::exists(
        dsl::produto_valores.filter(dsl::produto_id.eq(produto_id)),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false)
}

pub fn valor_mais_recente_para_produto(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto_id: i32,
) -> QueryResult<Option<ProdutoValorMaisRecente>> {
    let sql = format!(
        "select
            sum(valor) / count(1) as media_ultimos_30_dias,
            (select valor from produto_valores where produto_id = {} order by data desc, valor desc limit 1) as ultimo_valor
        from produto_valores
        where produto_id = {} and data >= current_date - interval '30 days'",
        produto_id, produto_id
    );

    let valor = diesel::sql_query(sql).load::<ProdutoValorMaisRecente>(conn);
    let valor = match_ok_return_err!(valor);

    if let Some(primeiro_valor) = valor.first() {
        return Ok(Some(primeiro_valor.clone()));
    }

    Ok(None)
}
