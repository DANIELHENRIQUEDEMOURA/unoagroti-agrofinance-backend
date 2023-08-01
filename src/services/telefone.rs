use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::telefones::dsl,
    models::telefone::{NovoTelefone, Telefone},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    telefone: NovoTelefone,
) -> QueryResult<Telefone> {
    diesel::insert_into(dsl::telefones)
        .values(telefone)
        .get_result::<Telefone>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Telefone> {
    dsl::telefones
        .filter(dsl::id.eq(id))
        .get_result::<Telefone>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    telefone: Telefone,
) -> QueryResult<Telefone> {
    diesel::update(dsl::telefones)
        .filter(dsl::id.eq(telefone.id))
        .set((
            dsl::pessoa_id.eq(telefone.pessoa_id),
            dsl::numero_com_ddd.eq(telefone.numero_com_ddd),
            dsl::eh_principal.eq(telefone.eh_principal),
        ))
        .get_result::<Telefone>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Telefone> {
    diesel::delete(dsl::telefones)
        .filter(dsl::id.eq(id))
        .get_result::<Telefone>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Telefone>> {
    dsl::telefones.get_results::<Telefone>(conn)
}
