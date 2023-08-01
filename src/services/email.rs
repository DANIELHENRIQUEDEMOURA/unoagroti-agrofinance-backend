use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::emails::dsl,
    models::email::{Email, NovoEmail},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    email: NovoEmail,
) -> QueryResult<Email> {
    diesel::insert_into(dsl::emails)
        .values(email)
        .get_result::<Email>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Email> {
    dsl::emails.filter(dsl::id.eq(id)).get_result::<Email>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    email: Email,
) -> QueryResult<Email> {
    diesel::update(dsl::emails)
        .filter(dsl::id.eq(email.id))
        .set((
            dsl::pessoa_id.eq(email.pessoa_id),
            dsl::email.eq(email.email),
            dsl::eh_principal.eq(email.eh_principal),
        ))
        .get_result::<Email>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Email> {
    diesel::delete(dsl::emails)
        .filter(dsl::id.eq(id))
        .get_result::<Email>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Email>> {
    dsl::emails.get_results::<Email>(conn)
}
