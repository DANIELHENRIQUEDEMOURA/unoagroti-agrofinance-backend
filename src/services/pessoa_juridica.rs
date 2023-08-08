use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::pessoa_juridicas::dsl,
    models::pessoa_juridica::{NovaPessoaJuridica, PessoaJuridica},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pessoa_juridica: NovaPessoaJuridica,
) -> QueryResult<PessoaJuridica> {
    diesel::insert_into(dsl::pessoa_juridicas)
        .values(pessoa_juridica)
        .get_result::<PessoaJuridica>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<PessoaJuridica> {
    dsl::pessoa_juridicas
        .filter(dsl::id.eq(id))
        .get_result::<PessoaJuridica>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pessoa_juridica: PessoaJuridica,
) -> QueryResult<PessoaJuridica> {
    diesel::update(dsl::pessoa_juridicas)
        .filter(dsl::id.eq(pessoa_juridica.id))
        .set((
            dsl::pessoa_id.eq(pessoa_juridica.pessoa_id),
            dsl::razao_social.eq(pessoa_juridica.razao_social),
            dsl::cnpj.eq(pessoa_juridica.cnpj),
        ))
        .get_result::<PessoaJuridica>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<PessoaJuridica> {
    diesel::delete(dsl::pessoa_juridicas)
        .filter(dsl::id.eq(id))
        .get_result::<PessoaJuridica>(conn)
}
