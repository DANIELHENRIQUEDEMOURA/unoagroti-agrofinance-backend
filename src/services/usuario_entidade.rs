use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult,
};

use crate::{
    db::schema::entidades::dsl as dsl_entidades,
    db::schema::pessoas::dsl as dsl_pessoas,
    db::schema::usuario_entidades::dsl,
    models::{
        entidade::{Entidade, EntidadeFE},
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
) -> QueryResult<Vec<EntidadeFE>> {
    let usuario_entidades = dsl::usuario_entidades
        .select(dsl::entidade_id)
        .filter(dsl::usuario_id.eq(usuario_id));

    dsl_entidades::entidades
        .inner_join(dsl_pessoas::pessoas.on(dsl_pessoas::id.eq(dsl_entidades::pessoa_id)))
        .filter(dsl_entidades::id.eq_any(usuario_entidades))
        .select((
            dsl_entidades::id,
            dsl_entidades::pessoa_id,
            dsl_pessoas::nome,
        ))
        .get_results::<EntidadeFE>(conn)
}
