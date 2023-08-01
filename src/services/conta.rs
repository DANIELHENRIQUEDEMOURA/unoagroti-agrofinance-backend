use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::contas::dsl,
    models::conta::{Conta, NovaConta},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    conta: NovaConta,
) -> QueryResult<Conta> {
    diesel::insert_into(dsl::contas)
        .values(conta)
        .get_result::<Conta>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Conta> {
    dsl::contas.filter(dsl::id.eq(id)).get_result::<Conta>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    conta: Conta,
) -> QueryResult<Conta> {
    diesel::update(dsl::contas)
        .filter(dsl::id.eq(conta.id))
        .set((
            dsl::entidade_id.eq(conta.entidade_id),
            dsl::nome.eq(conta.nome),
            dsl::deletado_as.eq(conta.deletado_as),
        ))
        .get_result::<Conta>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Conta> {
    diesel::delete(dsl::contas)
        .filter(dsl::id.eq(id))
        .get_result::<Conta>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Conta>> {
    dsl::contas.get_results::<Conta>(conn)
}

pub fn listar_da_entidade(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
) -> QueryResult<Vec<Conta>> {
    dsl::contas
        .filter(dsl::entidade_id.eq(entidade_id))
        .get_results::<Conta>(conn)
}
