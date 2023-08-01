use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::bancos::dsl,
    models::banco::{Banco, NovoBanco},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    banco: NovoBanco,
) -> QueryResult<Banco> {
    diesel::insert_into(dsl::bancos)
        .values(banco)
        .get_result::<Banco>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Banco> {
    dsl::bancos.filter(dsl::id.eq(id)).get_result::<Banco>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    banco: Banco,
) -> QueryResult<Banco> {
    diesel::update(dsl::bancos)
        .filter(dsl::id.eq(banco.id))
        .set((
            dsl::codigo.eq(banco.codigo),
            dsl::nome.eq(banco.nome),
            dsl::deletado_as.eq(banco.deletado_as),
        ))
        .get_result::<Banco>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Banco> {
    diesel::delete(dsl::bancos)
        .filter(dsl::id.eq(id))
        .get_result::<Banco>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Banco>> {
    dsl::bancos.get_results::<Banco>(conn)
}
