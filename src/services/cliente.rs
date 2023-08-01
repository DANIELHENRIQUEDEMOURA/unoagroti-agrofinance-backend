use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::clientes::dsl,
    models::cliente::{Cliente, NovoCliente},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    cliente: NovoCliente,
) -> QueryResult<Cliente> {
    diesel::insert_into(dsl::clientes)
        .values(cliente)
        .get_result::<Cliente>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Cliente> {
    dsl::clientes
        .filter(dsl::id.eq(id))
        .get_result::<Cliente>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    cliente: Cliente,
) -> QueryResult<Cliente> {
    diesel::update(dsl::clientes)
        .filter(dsl::id.eq(cliente.id))
        .set((
            dsl::pessoa_id.eq(cliente.pessoa_id),
            dsl::inscricao_estadual.eq(cliente.inscricao_estadual),
            dsl::inscricao_municipal.eq(cliente.inscricao_municipal),
        ))
        .get_result::<Cliente>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Cliente> {
    diesel::delete(dsl::clientes)
        .filter(dsl::id.eq(id))
        .get_result::<Cliente>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Cliente>> {
    dsl::clientes.get_results::<Cliente>(conn)
}
