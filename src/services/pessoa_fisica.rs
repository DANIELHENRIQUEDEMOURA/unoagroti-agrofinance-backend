use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::pessoa_fisicas::dsl,
    models::pessoa_fisica::{NovaPessoaFisica, PessoaFisica},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pessoa_fisica: NovaPessoaFisica,
) -> QueryResult<PessoaFisica> {
    diesel::insert_into(dsl::pessoa_fisicas)
        .values(pessoa_fisica)
        .get_result::<PessoaFisica>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<PessoaFisica> {
    dsl::pessoa_fisicas
        .filter(dsl::id.eq(id))
        .get_result::<PessoaFisica>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pessoa_fisica: PessoaFisica,
) -> QueryResult<PessoaFisica> {
    diesel::update(dsl::pessoa_fisicas)
        .filter(dsl::id.eq(pessoa_fisica.id))
        .set((
            dsl::pessoa_id.eq(pessoa_fisica.pessoa_id),
            dsl::sobrenome.eq(pessoa_fisica.sobrenome),
            dsl::cpf.eq(pessoa_fisica.cpf),
        ))
        .get_result::<PessoaFisica>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<PessoaFisica> {
    diesel::delete(dsl::pessoa_fisicas)
        .filter(dsl::id.eq(id))
        .get_result::<PessoaFisica>(conn)
}
