use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::centro_custos::dsl,
    db::schema::duplicatas::dsl as dsl_duplicatas,
    db::schema::safras::dsl as dsl_safras,
    models::centro_custo::{CentroCusto, NovoCentroCusto},
    types::{AgroError, AgroResult},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    centro_custo: NovoCentroCusto,
) -> QueryResult<CentroCusto> {
    diesel::insert_into(dsl::centro_custos)
        .values(centro_custo)
        .get_result::<CentroCusto>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<CentroCusto> {
    dsl::centro_custos
        .filter(dsl::id.eq(id))
        .get_result::<CentroCusto>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    centro_custo: CentroCusto,
) -> QueryResult<CentroCusto> {
    diesel::update(dsl::centro_custos)
        .filter(dsl::id.eq(centro_custo.id))
        .set((
            dsl::entidade_id.eq(centro_custo.entidade_id),
            dsl::centro_custo_id.eq(centro_custo.centro_custo_id),
            dsl::nome.eq(centro_custo.nome),
            dsl::descricao.eq(centro_custo.descricao),
        ))
        .get_result::<CentroCusto>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> AgroResult<CentroCusto> {
    // Se tem lançamento não pode deletar
    let tem_lancamento = diesel::dsl::select(diesel::dsl::exists(
        dsl_duplicatas::duplicatas.filter(dsl_duplicatas::centro_custo_id.eq(id)),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false);

    if tem_lancamento {
        return Err(AgroError::Custom("Não será possível remover o centro de custo porque existem lançamentos atrelados a ele"));
    }

    let tem_vinculo_safra = diesel::dsl::select(diesel::dsl::exists(
        dsl_safras::safras.filter(dsl_safras::centro_custo_id.eq(id)),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false);

    if tem_vinculo_safra {
        return Err(AgroError::Custom(
            "Não será possível remover o centro de custo pois a mesmo está atrelado a uma safra",
        ));
    }

    diesel::delete(dsl::centro_custos)
        .filter(dsl::id.eq(id))
        .get_result::<CentroCusto>(conn)
        .map_err(|err| AgroError::Diesel(err))
}

pub fn listar_da_entidade(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
) -> QueryResult<Vec<CentroCusto>> {
    dsl::centro_custos
        .filter(dsl::entidade_id.eq(entidade_id))
        .order(dsl::nome)
        .get_results::<CentroCusto>(conn)
}
