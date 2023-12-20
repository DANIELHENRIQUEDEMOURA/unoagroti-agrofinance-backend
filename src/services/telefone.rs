use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    result::Error as DieselError,
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::telefones::dsl,
    models::telefone::{NovoTelefone, Telefone},
};

pub fn pegar_pelo_numero_pessoa_id(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pessoa_id: i32,
    numero_com_ddd: String,
) -> QueryResult<Telefone> {
    dsl::telefones
        .filter(dsl::pessoa_id.eq(pessoa_id))
        .filter(dsl::numero_com_ddd.eq(numero_com_ddd))
        .get_result::<Telefone>(conn)
}

pub fn salvar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    telefone: NovoTelefone,
) -> QueryResult<Telefone> {
    let telefone_salvo =
        pegar_pelo_numero_pessoa_id(conn, telefone.pessoa_id, telefone.numero_com_ddd.clone());

    match telefone_salvo {
        Ok(telefone_salvo) => diesel::update(dsl::telefones)
            .filter(dsl::id.eq(telefone_salvo.id))
            .set((dsl::eh_principal.eq(telefone.eh_principal),))
            .get_result::<Telefone>(conn),
        Err(DieselError::NotFound) => diesel::insert_into(dsl::telefones)
            .values(telefone)
            .get_result::<Telefone>(conn),
        err => err,
    }
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Telefone> {
    diesel::delete(dsl::telefones)
        .filter(dsl::id.eq(id))
        .get_result::<Telefone>(conn)
}
