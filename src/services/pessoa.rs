use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::pessoa_fisicas::dsl as dsl_pf,
    db::schema::pessoa_juridicas::dsl as dsl_pj,
    db::schema::pessoas::dsl,
    models::pessoa::{NovaPessoa, Pessoa, PessoaFE},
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

pub fn listar_com_filtro(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: Option<i32>,
    filtro_nome: Option<String>,
) -> QueryResult<Vec<PessoaFE>> {
    let mut query = dsl::pessoas
        .left_join(dsl_pf::pessoa_fisicas.on(dsl_pf::pessoa_id.eq(dsl::id)))
        .left_join(dsl_pj::pessoa_juridicas.on(dsl_pj::pessoa_id.eq(dsl::id)))
        .select((
            dsl::id,
            dsl::nome,
            dsl_pf::cpf.nullable(),
            dsl_pj::cnpj.nullable(),
        ))
        .into_boxed();

    if let Some(ref filtro) = id {
        query = query.filter(dsl::id.eq(filtro));
    }

    if let Some(ref filtro) = filtro_nome {
        query = query.filter(dsl::nome.ilike(format!("%{}%", filtro)));
    }

    query
        .order(dsl::nome)
        .limit(20)
        .get_results::<PessoaFE>(conn)
}
