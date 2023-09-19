use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult,
};

use crate::{
    db::schema::entidades::dsl as entidades_dsl,
    db::schema::usuario_entidades::dsl,
    models::{
        entidade::Entidade,
        usuario_entidade::{NovoUsuarioEntidade, UsuarioEntidade},
    },
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    usuario_entidade: NovoUsuarioEntidade,
) -> QueryResult<UsuarioEntidade> {
    diesel::insert_into(dsl::usuario_entidades)
        .values(usuario_entidade)
        .get_result::<UsuarioEntidade>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    usuario_id: i32,
    entidade_id: i32,
) -> QueryResult<UsuarioEntidade> {
    diesel::delete(dsl::usuario_entidades)
        .filter(dsl::usuario_id.eq(usuario_id))
        .filter(dsl::entidade_id.eq(entidade_id))
        .get_result::<UsuarioEntidade>(conn)
}

pub fn listar_entidades_do_usuario(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    usuario_id: i32,
) -> QueryResult<Entidade> {
    let usuario_entidades = dsl::usuario_entidades
        .select(dsl::entidade_id)
        .filter(dsl::usuario_id.eq(usuario_id));

    entidades_dsl::entidades
        .filter(entidades_dsl::id.eq_any(usuario_entidades))
        .get_result::<Entidade>(conn)
}
