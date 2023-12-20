use bigdecimal::Zero;
use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::tipos::dsl as dsl_tipos,
    db::schema::produtos::dsl,
    models::produto::{
        InfoProdutoMelhorEficienciaFE, InfoProdutoMelhorEficienciaTecnicaFinanceiraFE, NovoProduto,
        Produto, ProdutoFE,
    },
    types::{AgroError, AgroResult, PaginateResult, PaginateData}, match_ok_return_agro_err,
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
) -> QueryResult<ProdutoFE> {
    dsl::produtos
        .inner_join(dsl_tipos::tipos.on(dsl_tipos::id.eq(dsl::unidade_medida_id)))
        .select((
            dsl::id,
            dsl::tipo_id,
            dsl::unidade_medida_id,
            dsl_tipos::nome,  // unidade_medida_nome
            dsl_tipos::chave,  // unidade_medida_chave
            dsl::nome,
            dsl::descricao,
        ))
        .filter(dsl::id.eq(id))
        .get_result::<ProdutoFE>(conn)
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

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> AgroResult<Produto> {
    let tem_valor = super::produto_valor::tem_valor_lancado_para_produto(conn, id);
    if tem_valor {
        return Err(AgroError::Custom("Não será possível remover o produto porque existem valores atrelados a ele"));
    }

    let tem_duplicata_detalhes = super::duplicata_detalhe::tem_lancado_envolvendo_produto(conn, id);
    if tem_duplicata_detalhes {
        return Err(AgroError::Custom("Não será possível remover o produto porque existem lançamentos financeiros atrelados a ele"));
    }

    let tem_estoque_produtos = super::estoque_produto::tem_lancado_envolvendo_produto(conn, id);
    if tem_estoque_produtos {
        return Err(AgroError::Custom("Não será possível remover o produto porque existem lançamentos no estoque atrelados a ele"));
    }

    let tem_safras = super::safra::tem_safra_plantando_produto(conn, id);
    if tem_safras {
        return Err(AgroError::Custom("Não será possível remover o produto porque existem safras que estão plantando ele"));
    }

    diesel::delete(dsl::produtos)
        .filter(dsl::id.eq(id))
        .get_result::<Produto>(conn)
        .map_err(|err| AgroError::Diesel(err))
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Produto>> {
    dsl::produtos.order(dsl::nome).get_results::<Produto>(conn)
}

pub fn listar_com_filtros(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: Option<i32>,
    filtro_nome: Option<String>,
) -> QueryResult<Vec<Produto>> {
    let mut query = dsl::produtos.into_boxed();

    if let Some(ref filtro) = id {
        query = query.filter(dsl::id.eq(filtro));
    }

    if let Some(ref filtro) = filtro_nome {
        query = query.filter(dsl::nome.ilike(format!("%{}%", filtro)));
    }

    query.order(dsl::nome).limit(20).get_results::<Produto>(conn)
}

pub fn paginate(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pagination: actix_web_pagination::Pagination,
    filtro_tipo_id: Option<i32>,
    filtro_nome: Option<String>,
) -> PaginateResult<Vec<Produto>> {
    macro_rules! monta_query {
        ($filtro_tipo_id:expr, $filtro_nome:expr) => {{
            let mut query = dsl::produtos.into_boxed();

            if let Some(ref filtro) = filtro_tipo_id {
                query = query.filter(dsl::tipo_id.eq(filtro));
            }

            if let Some(ref filtro) = filtro_nome {
                query = query.filter(dsl::nome.ilike(format!("%{}%", filtro)));
            }

            query
        }};
    }

    let query = monta_query!(filtro_tipo_id, filtro_nome);
    let dados = crate::include_query_pagination!(
        query.order((dsl::tipo_id, dsl::nome)),
        pagination
    ).get_results::<Produto>(conn);

    let dados = crate::match_ok_return_err!(dados);

    let query = monta_query!(filtro_tipo_id, filtro_nome);
    let total_registros = query.count().get_result::<i64>(conn);
    let total_registros = crate::match_ok_return_err!(total_registros);

    Ok(PaginateData {
        dados,
        total_registros,
    })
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

pub fn listar_do_tipo_com_filtros(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    tipo_id: i32,
    id: Option<i32>,
    filtro_nome: Option<String>,
) -> QueryResult<Vec<Produto>> {
    let mut query = dsl::produtos.into_boxed();

    if let Some(ref filtro) = id {
        query = query.filter(dsl::id.eq(filtro));
    }

    if let Some(ref filtro) = filtro_nome {
        query = query.filter(dsl::nome.ilike(format!("%{}%", filtro)));
    }

    query.filter(dsl::tipo_id.eq(tipo_id)).order(dsl::nome).limit(20).get_results::<Produto>(conn)
}

pub fn listar_exceto_do_tipo(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    tipo_id: i32,
) -> QueryResult<Vec<Produto>> {
    dsl::produtos
        .filter(dsl::tipo_id.ne(tipo_id))
        .order(dsl::nome)
        .get_results::<Produto>(conn)
}

pub fn listar_exceto_do_tipo_com_filtro(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    tipo_id: i32,
    id: Option<i32>,
    filtro_nome: Option<String>,
) -> QueryResult<Vec<Produto>> {
    let mut query = dsl::produtos.into_boxed();

    if let Some(ref filtro) = id {
        query = query.filter(dsl::id.eq(filtro));
    }

    if let Some(ref filtro) = filtro_nome {
        query = query.filter(dsl::nome.ilike(format!("%{}%", filtro)));
    }

    query
        .filter(dsl::tipo_id.ne(tipo_id))
        .order(dsl::nome)
        .limit(20)
        .get_results::<Produto>(conn)
}

pub fn melhor_eficiencia(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pratica_agricola_id: i32,
    produto_plantado_id: i32,
    produto_usar_id: i32,
) -> AgroResult<InfoProdutoMelhorEficienciaFE> {
    let erro_sem_dados = Err(AgroError::Custom(
        "Infelizamente não temos dados suficientes para indicar a dosagem que resulta na melhor eficiência do produto",
    ));

    let base_sql = format!(
        "select
            s.peso_colhido,
            round(sum(ep.quantidade) / s.area_ha, 2) as quantidade_por_ha
        from
            safras s
            join safra_uso_produtos sup on sup.safra_id = s.id
            join estoque_produtos ep on ep.id = sup.lancamento_baixa_estoque_id
        where
            sup.pratica_agricola_id = {}
            and s.produto_plantado_id = {}
            and ep.produto_id = {}
        group by
            s.id
        order by",
        pratica_agricola_id, produto_plantado_id, produto_usar_id
    );

    let info_eficiencia = diesel::sql_query(format!("{} sum(ep.quantidade) / s.area_ha", base_sql))
        .load::<InfoProdutoMelhorEficienciaTecnicaFinanceiraFE>(conn);

    let info_eficiencia = match info_eficiencia {
        Ok(info_eficiencia) => {
            if info_eficiencia.is_empty(){
                return erro_sem_dados;
            } else {
                info_eficiencia   
            }
        },
        _ => {
            return Err(AgroError::Custom(
                "Não foi possivel localizar a informações para definir a melhor performance tecnica, contate o suporte!!",
            ))
        }
    };

    let melhor_tecnica = diesel::sql_query(format!("{} s.peso_colhido desc limit 1", base_sql))
    .load::<InfoProdutoMelhorEficienciaTecnicaFinanceiraFE>(conn);

    let melhor_tecnica = match melhor_tecnica {
        Ok(melhor_tecnica) => {
            if melhor_tecnica.is_empty(){
                return erro_sem_dados;
            } else {
                melhor_tecnica.first().cloned().unwrap()
            }
        },
        _ => {
            return Err(AgroError::Custom(
                "Não foi possivel localizar a informações para definir a melhor performance tecnica, contate o suporte!!",
            ))
        }
    };

    let melhor_financeira = diesel::sql_query(format!("{} s.peso_colhido / (sum(ep.quantidade) / s.area_ha) desc limit 1", base_sql))
    .load::<InfoProdutoMelhorEficienciaTecnicaFinanceiraFE>(conn);

    let melhor_financeira = match melhor_financeira {
        Ok(melhor_financeira) => {
            if melhor_financeira.is_empty(){
                return erro_sem_dados;
            } else {
                melhor_financeira.first().cloned().unwrap()
            }
        },
        _ => {
            return Err(AgroError::Custom(
                "Não foi possivel localizar a informações para definir a melhor performance tecnica, contate o suporte!!",
            ))
        }
    };

    let mut custo_rec_financeira = bigdecimal::BigDecimal::zero();
    let mut custo_rec_tecnica = bigdecimal::BigDecimal::zero();
    let mut custo_defasadao = true;

    let valor_mais_recente = super::produto_valor::valor_mais_recente_para_produto(conn, produto_usar_id);
    let valor_mais_recente = match_ok_return_agro_err!(valor_mais_recente);

    match valor_mais_recente {
        Some(valor_mais_recente) => {
            if let Some(media_ultimos_30_dias) = valor_mais_recente.media_ultimos_30_dias {
                custo_rec_financeira = media_ultimos_30_dias.clone() * melhor_financeira.quantidade_por_ha.clone();
                custo_rec_tecnica = media_ultimos_30_dias * melhor_tecnica.quantidade_por_ha.clone();
                custo_defasadao = false;
            } else if let Some(ultimo_valor) = valor_mais_recente.ultimo_valor {
                custo_rec_financeira = ultimo_valor.clone() * melhor_financeira.quantidade_por_ha.clone();
                custo_rec_tecnica = ultimo_valor * melhor_tecnica.quantidade_por_ha.clone();
            }
        },
        None => {},
    }

    Ok(InfoProdutoMelhorEficienciaFE {
        pratica_agricola_id,
        produto_plantado_id,
        produto_usar_id,
        info_eficiencia,
        quantidade_rec_financeira: melhor_financeira.quantidade_por_ha,
        quantidade_rec_tecnica: melhor_tecnica.quantidade_por_ha,
        custo_rec_financeira: custo_rec_financeira.round(2), 
        custo_rec_tecnica: custo_rec_tecnica.round(2), 
        custo_defasadao, 
    })
}
