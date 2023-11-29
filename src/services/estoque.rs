use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::estoques::dsl,
    models::estoque::{Estoque, NovoEstoque},
    types::{AgroError, AgroResult},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    estoque: NovoEstoque,
) -> QueryResult<Estoque> {
    diesel::insert_into(dsl::estoques)
        .values(estoque)
        .get_result::<Estoque>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Estoque> {
    dsl::estoques
        .filter(dsl::id.eq(id))
        .get_result::<Estoque>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    estoque: Estoque,
) -> QueryResult<Estoque> {
    diesel::update(dsl::estoques)
        .filter(dsl::id.eq(estoque.id))
        .set((
            dsl::entidade_id.eq(estoque.entidade_id),
            dsl::nome.eq(estoque.nome),
        ))
        .get_result::<Estoque>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> AgroResult<Estoque> {
    let tem_estoque_produto = super::estoque_produto::tem_registro_no_estoque(conn, id);
    if tem_estoque_produto {
        return Err(AgroError::Custom(
            "Não será possível remover pois o mesmo tem movimentações",
        ));
    }

    diesel::delete(dsl::estoques)
        .filter(dsl::id.eq(id))
        .get_result::<Estoque>(conn)
        .map_err(|err| AgroError::Diesel(err))
}

pub fn listar_da_entidade(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
) -> QueryResult<Vec<Estoque>> {
    dsl::estoques
        .filter(dsl::entidade_id.eq(entidade_id))
        .order(dsl::nome)
        .get_results::<Estoque>(conn)
}
