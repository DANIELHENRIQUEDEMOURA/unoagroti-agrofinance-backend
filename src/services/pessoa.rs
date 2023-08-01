use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::pessoas::dsl,
    models::pessoa::{NovaPessoa, Pessoa},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pessoa: NovaPessoa,
) -> QueryResult<Pessoa> {
    diesel::insert_into(dsl::pessoas)
        .values(pessoa)
        .get_result::<Pessoa>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Pessoa> {
    dsl::pessoas
        .filter(dsl::id.eq(id))
        .get_result::<Pessoa>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pessoa: Pessoa,
) -> QueryResult<Pessoa> {
    diesel::update(dsl::pessoas)
        .filter(dsl::id.eq(pessoa.id))
        .set((
            dsl::nome.eq(pessoa.nome),
            dsl::data_nascimento.eq(pessoa.data_nascimento),
        ))
        .get_result::<Pessoa>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Pessoa> {
    diesel::delete(dsl::pessoas)
        .filter(dsl::id.eq(id))
        .get_result::<Pessoa>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Pessoa>> {
    dsl::pessoas.get_results::<Pessoa>(conn)
}
