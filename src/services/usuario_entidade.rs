use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::usuario_entidades::dsl,
    models::usuario_entidade::{NovoUsuarioEntidade, UsuarioEntidade},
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
