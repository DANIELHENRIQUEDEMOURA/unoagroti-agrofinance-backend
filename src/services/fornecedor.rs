use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::fornecedores::dsl,
    models::fornecedor::{Fornecedor, NovoFornecedor},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    fornecedor: NovoFornecedor,
) -> QueryResult<Fornecedor> {
    diesel::insert_into(dsl::fornecedores)
        .values(fornecedor)
        .get_result::<Fornecedor>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Fornecedor> {
    dsl::fornecedores
        .filter(dsl::id.eq(id))
        .get_result::<Fornecedor>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    fornecedor: Fornecedor,
) -> QueryResult<Fornecedor> {
    diesel::update(dsl::fornecedores)
        .filter(dsl::id.eq(fornecedor.id))
        .set((
            dsl::pessoa_id.eq(fornecedor.pessoa_id),
            dsl::inscricao_estadual.eq(fornecedor.inscricao_estadual),
            dsl::inscricao_municipal.eq(fornecedor.inscricao_municipal),
        ))
        .get_result::<Fornecedor>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Fornecedor> {
    diesel::delete(dsl::fornecedores)
        .filter(dsl::id.eq(id))
        .get_result::<Fornecedor>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Fornecedor>> {
    dsl::fornecedores.get_results::<Fornecedor>(conn)
}
