use diesel::result::Error as DieselError;

use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::usuario_configuracoes::dsl,
    models::usuario_configuracao::{NovaUsuarioConfiguracao, UsuarioConfiguracao},
};

pub fn salvar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    usuario_configuracao: NovaUsuarioConfiguracao,
) -> QueryResult<UsuarioConfiguracao> {
    let configuracao_salva = dsl::usuario_configuracoes
        .filter(dsl::usuario_id.eq(usuario_configuracao.usuario_id))
        .filter(dsl::chave.eq(usuario_configuracao.chave.clone()))
        .get_result::<UsuarioConfiguracao>(conn);

    return match configuracao_salva {
        Ok(_) => diesel::update(dsl::usuario_configuracoes)
            .filter(dsl::usuario_id.eq(usuario_configuracao.usuario_id))
            .filter(dsl::chave.eq(usuario_configuracao.chave.clone()))
            .set((dsl::valor.eq(usuario_configuracao.valor),))
            .get_result::<UsuarioConfiguracao>(conn),

        Err(DieselError::NotFound) => diesel::insert_into(dsl::usuario_configuracoes)
            .values(usuario_configuracao)
            .get_result::<UsuarioConfiguracao>(conn),

        Err(err) => Err(err),
    };
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    usuario_id: i32,
) -> QueryResult<Vec<UsuarioConfiguracao>> {
    dsl::usuario_configuracoes
        .filter(dsl::usuario_id.eq(usuario_id))
        .get_results::<UsuarioConfiguracao>(conn)
}
