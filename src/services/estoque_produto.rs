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
    types::{PaginateData, PaginateResult},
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

pub fn tem_lancado_envolvendo_produto(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    produto_id: i32,
) -> bool {
    diesel::dsl::select(diesel::dsl::exists(
        dsl::estoque_produtos.filter(dsl::produto_id.eq(produto_id)),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false)
}

pub fn listar_fe_no_estoque_id(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    estoque_id: i32,
    pagination: actix_web_pagination::Pagination,
    filtro_produto: Option<String>,
    filtro_quantidade: Option<bigdecimal::BigDecimal>,
    filtro_data: Option<chrono::NaiveDate>,
) -> PaginateResult<Vec<EstoqueProdutoFE>> {
    macro_rules! monta_query {
        ($filtro_produto:expr, $filtro_quantidade:expr, $filtro_data:expr) => {{
            let mut query = dsl::estoque_produtos
                .inner_join(dsl_estoques::estoques)
                .inner_join(dsl_produtos::produtos)
                .filter(dsl::estoque_id.eq(estoque_id))
                .into_boxed();

            if let Some(ref filtro) = filtro_produto {
                query = query.filter(dsl_produtos::nome.ilike(format!("%{}%", filtro)));
            }

            if let Some(ref filtro) = filtro_quantidade {
                query = query.filter(dsl::quantidade.eq(filtro));
            }

            if let Some(ref filtro) = filtro_data {
                query = query.filter(dsl::data.eq(filtro));
            }

            query
        }};
    }

    let query = monta_query!(filtro_produto, filtro_quantidade, filtro_data);
    let dados = query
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
        .order((dsl::data.desc(), dsl::id.desc()))
        .limit(pagination.per_page().into())
        .offset((pagination.page() * pagination.per_page()).into())
        .get_results::<EstoqueProdutoFE>(conn);

    let dados = crate::match_ok_return_err!(dados);

    let query = monta_query!(filtro_produto, filtro_quantidade, filtro_data);
    let total_registros = query.count().get_result::<i64>(conn);
    let total_registros = crate::match_ok_return_err!(total_registros);

    Ok(PaginateData {
        dados,
        total_registros,
    })
}

pub fn deletar_pelo_duplica_detalhe_ids(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    duplica_detalhe_ids: Vec<i32>,
) -> QueryResult<EstoqueProduto> {
    diesel::delete(dsl::estoque_produtos)
        .filter(dsl::duplicata_detalhe_id.eq_any(duplica_detalhe_ids))
        .get_result::<EstoqueProduto>(conn)
}

pub fn tem_registro_no_estoque(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    estoque_id: i32,
) -> bool {
    diesel::dsl::select(diesel::dsl::exists(
        dsl::estoque_produtos.filter(dsl::estoque_id.eq(estoque_id)),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false)
}
