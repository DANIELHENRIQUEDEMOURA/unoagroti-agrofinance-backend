extern crate bcrypt;

use diesel::result::Error as DieselError;

use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::usuarios::dsl,
    models::usuario::{NovoUsuario, Usuario},
};

pub enum ErroCriar {
    NomeDeUsuarioEmUso,
    OutroErro(DieselError),
}

impl From<DieselError> for ErroCriar {
    fn from(err: DieselError) -> Self {
        ErroCriar::OutroErro(err)
    }
}

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    usuario: NovoUsuario,
) -> Result<Usuario, ErroCriar> {
    let usuario_ja_existe = pegar_pelo_login(conn, usuario.login.clone());

    match usuario_ja_existe {
        Ok(_) => Err(ErroCriar::NomeDeUsuarioEmUso),
        Err(DieselError::NotFound) => diesel::insert_into(dsl::usuarios)
            .values(usuario)
            .get_result::<Usuario>(conn)
            .map_err(|err| ErroCriar::OutroErro(err)),
        Err(err) => Err(ErroCriar::OutroErro(err)),
    }
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Usuario> {
    dsl::usuarios
        .filter(dsl::id.eq(id))
        .get_result::<Usuario>(conn)
}

pub fn pegar_pelo_login(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    login: String,
) -> QueryResult<Usuario> {
    dsl::usuarios
        .filter(dsl::login.eq(login))
        .get_result::<Usuario>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    usuario: Usuario,
) -> QueryResult<Usuario> {
    diesel::update(dsl::usuarios)
        .filter(dsl::id.eq(usuario.id))
        .set((
            dsl::pessoa_id.eq(usuario.pessoa_id),
            dsl::login.eq(usuario.login),
            dsl::senha.eq(usuario.senha),
            dsl::ultimo_acesso.eq(usuario.ultimo_acesso),
            dsl::ultima_mundaca_senha.eq(usuario.ultima_mundaca_senha),
            dsl::deletado_as.eq(usuario.deletado_as),
        ))
        .get_result::<Usuario>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Usuario> {
    diesel::delete(dsl::usuarios)
        .filter(dsl::id.eq(id))
        .get_result::<Usuario>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Usuario>> {
    dsl::usuarios.get_results::<Usuario>(conn)
}

pub fn hash_senha(senha: String) -> String {
    bcrypt::hash(senha, bcrypt::DEFAULT_COST).unwrap()
}

pub fn autenticar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    login: String,
    senha: String,
) -> Option<crate::types::SessaoUsuarioAutenticado> {
    let usuario = pegar_pelo_login(conn, login);

    match usuario {
        Ok(usuario) => match bcrypt::verify(senha, &usuario.senha).unwrap() {
            true => Some(crate::types::SessaoUsuarioAutenticado {
                usuario_id: usuario.id,
                entidade_sessao: crate::types::SessaoEntidade {
                    id: 1,
                    nome: "Fazendo baba".to_string(),
                },
            }),
            false => None,
        },
        Err(_) => None,
    }
}
