use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::pessoa_fisicas::dsl,
    db::schema::pessoas::dsl as dsl_pessoas,
    models::pessoa_fisica::{NovaPessoaFisica, PessoaFisica, PessoaFisicaFE},
    types::{AgroError, AgroResult},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    mut pessoa_fisica: NovaPessoaFisica,
) -> AgroResult<PessoaFisica> {
    pessoa_fisica.cpf = super::limpa_numero(pessoa_fisica.cpf);

    if !cpf_cnpj::cpf::validate(&pessoa_fisica.cpf) {
        return Err(AgroError::Custom(
            "Não sejá possível salvar porque o CPF não é válido",
        ));
    }

    diesel::insert_into(dsl::pessoa_fisicas)
        .values(pessoa_fisica)
        .get_result::<PessoaFisica>(conn)
        .map_err(|err| AgroError::Diesel(err))
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<PessoaFisica> {
    dsl::pessoa_fisicas
        .filter(dsl::id.eq(id))
        .get_result::<PessoaFisica>(conn)
}

pub fn pegar_pelo_pessoa_id(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pessoa_id: i32,
) -> QueryResult<PessoaFisica> {
    dsl::pessoa_fisicas
        .filter(dsl::pessoa_id.eq(pessoa_id))
        .get_result::<PessoaFisica>(conn)
}

pub fn pegar_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<PessoaFisicaFE> {
    dsl::pessoa_fisicas
        .inner_join(dsl_pessoas::pessoas)
        .filter(dsl::id.eq(id))
        .select((
            dsl::id,
            dsl::pessoa_id,
            dsl_pessoas::nome,
            dsl::sobrenome,
            dsl::cpf,
        ))
        .get_result::<PessoaFisicaFE>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    mut pessoa_fisica: PessoaFisica,
) -> AgroResult<PessoaFisica> {
    pessoa_fisica.cpf = super::limpa_numero(pessoa_fisica.cpf);

    if !cpf_cnpj::cpf::validate(&pessoa_fisica.cpf) {
        return Err(AgroError::Custom(
            "Não sejá possível salvar porque o CPF não é válido",
        ));
    }

    diesel::update(dsl::pessoa_fisicas)
        .filter(dsl::id.eq(pessoa_fisica.id))
        .set((
            dsl::pessoa_id.eq(pessoa_fisica.pessoa_id),
            dsl::sobrenome.eq(pessoa_fisica.sobrenome),
            dsl::cpf.eq(pessoa_fisica.cpf),
        ))
        .get_result::<PessoaFisica>(conn)
        .map_err(|err| AgroError::Diesel(err))
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<PessoaFisica> {
    diesel::delete(dsl::pessoa_fisicas)
        .filter(dsl::id.eq(id))
        .get_result::<PessoaFisica>(conn)
}

pub fn pegar_pelo_cpf(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    cpf: String,
) -> QueryResult<PessoaFisica> {
    dsl::pessoa_fisicas
        .filter(dsl::cpf.eq(super::limpa_numero(cpf)))
        .get_result::<PessoaFisica>(conn)
}

pub fn listar_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<PessoaFisicaFE>> {
    dsl::pessoa_fisicas
        .inner_join(dsl_pessoas::pessoas)
        .select((
            dsl::id,
            dsl::pessoa_id,
            dsl_pessoas::nome,
            dsl::sobrenome,
            dsl::cpf,
        ))
        .get_results::<PessoaFisicaFE>(conn)
}
