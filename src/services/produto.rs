use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::produtos::dsl,
    models::produto::{
        InfoProdutoMelhorEficienciaFE, InfoProdutoMelhorEficienciaTecnicaFinanceiraFE, NovoProduto,
        Produto,
    },
    types::{AgroError, AgroResult},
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

pub fn listar_exceto_do_tipo(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    tipo_id: i32,
) -> QueryResult<Vec<Produto>> {
    dsl::produtos
        .filter(dsl::tipo_id.ne(tipo_id))
        .order(dsl::nome)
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
            sum(ep.quantidade) / s.area_ha as quantidade_por_ha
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

    let melhor_tecnica = diesel::sql_query(format!("{} s.peso_colhido desc", base_sql))
        .load::<InfoProdutoMelhorEficienciaTecnicaFinanceiraFE>(conn);

    let melhor_tecnica = match melhor_tecnica {
        Ok(melhor_tecnica) => {
            if melhor_tecnica.is_empty(){
                return erro_sem_dados;
            } else {
                melhor_tecnica   
            }
        },
        _ => {
            return Err(AgroError::Custom(
                "Não foi possivel localizar a informações para definir a melhor performance tecnica, contate o suporte!!",
            ))
        }
    };

    let melhor_financeira = diesel::sql_query(format!(
        "{} s.peso_colhido / (sum(ep.quantidade) / s.area_ha) desc",
        base_sql
    ))
    .load::<InfoProdutoMelhorEficienciaTecnicaFinanceiraFE>(conn);

    let melhor_financeira = match melhor_financeira {
        Ok(melhor_financeira) => {
            if melhor_financeira.is_empty(){
                return erro_sem_dados;
            } else {
                melhor_financeira   
            }
        },
        _ => {
            return Err(AgroError::Custom(
                "Não foi possivel localizar a informações para definir a melhor performance financeira, contate o suporte!!",
            ))
        }
    };

    Ok(InfoProdutoMelhorEficienciaFE {
        pratica_agricola_id,
        produto_plantado_id,
        produto_usar_id,
        tecnica: melhor_tecnica,
        financeira: melhor_financeira,
    })
}
