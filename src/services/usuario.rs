extern crate bcrypt;

use diesel::result::Error as DieselError;

use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::models::pessoa::Pessoa;
use crate::models::usuario::UsuarioFE;
use crate::{
    db::schema::pessoas::dsl as dsl_pessoa,
    db::schema::pessoas::table as tabela_pessoas,
    db::schema::usuario_entidades::dsl as dsl_usuario_entidades,
    db::schema::usuarios::dsl,
    db::schema::usuarios::table as tabela_usuarios,
    models::usuario::{NovoUsuario, Usuario},
};

use super::current_timestamp;

pub enum ErroSalvar {
    NomeDeUsuarioEmUso,
    OutroErro(DieselError),
}

impl From<DieselError> for ErroSalvar {
    fn from(err: DieselError) -> Self {
        ErroSalvar::OutroErro(err)
    }
}

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    usuario: NovoUsuario,
) -> Result<Usuario, ErroSalvar> {
    let usuario_ja_existe = pegar_pelo_login(conn, usuario.login.clone());

    match usuario_ja_existe {
        Ok(_) => Err(ErroSalvar::NomeDeUsuarioEmUso),
        Err(DieselError::NotFound) => diesel::insert_into(dsl::usuarios)
            .values(usuario)
            .get_result::<Usuario>(conn)
            .map_err(|err| ErroSalvar::OutroErro(err)),
        Err(err) => Err(ErroSalvar::OutroErro(err)),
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

pub fn pegar_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<UsuarioFE> {
    tabela_usuarios
        .filter(dsl::id.eq(id))
        .inner_join(tabela_pessoas)
        .select((dsl::id, dsl_pessoa::nome, dsl::login))
        .get_result::<UsuarioFE>(conn)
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
) -> Result<Usuario, ErroSalvar> {
    let usuario_ja_existe = pegar_pelo_login(conn, usuario.login.clone());

    let erro_localizar_usuario_pelo_login = match usuario_ja_existe {
        Ok(usuario_ja_existe) => {
            if usuario_ja_existe.id != usuario.id {
                Some(ErroSalvar::NomeDeUsuarioEmUso);
            }

            None
        }
        Err(DieselError::NotFound) => None,
        Err(err) => Some(ErroSalvar::OutroErro(err)),
    };

    match erro_localizar_usuario_pelo_login {
        Some(erro) => Err(erro),
        None => diesel::update(dsl::usuarios)
            .filter(dsl::id.eq(usuario.id))
            .set((
                dsl::login.eq(usuario.login),
                dsl::senha.eq(usuario.senha),
                dsl::ultima_mundaca_senha.eq(usuario.ultima_mundaca_senha),
            ))
            .get_result::<Usuario>(conn)
            .map_err(|err| ErroSalvar::OutroErro(err)),
    }
}

pub fn inativar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Usuario> {
    diesel::update(dsl::usuarios)
        .filter(dsl::id.eq(id))
        .set((dsl::deletado_as.eq(current_timestamp()),))
        .get_result::<Usuario>(conn)
}

pub fn listar_com_pessoa(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<(Usuario, Pessoa)>> {
    tabela_usuarios
        .inner_join(tabela_pessoas)
        .select((Usuario::as_select(), Pessoa::as_select()))
        .get_results::<(Usuario, Pessoa)>(conn)
}

pub fn listar_com_pessoa_da_entidade(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
) -> QueryResult<Vec<(Usuario, Pessoa)>> {
    tabela_usuarios
        .inner_join(dsl_usuario_entidades::usuario_entidades)
        .inner_join(tabela_pessoas)
        .filter(dsl_usuario_entidades::entidade_id.eq(entidade_id))
        .select((Usuario::as_select(), Pessoa::as_select()))
        .get_results::<(Usuario, Pessoa)>(conn)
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
            true => {
                let usuario_fe = pegar_fe(conn, usuario.id).unwrap();
                let entidades = crate::services::usuario_entidade::listar_entidades_do_usuario(
                    conn, usuario.id,
                );
                let entidades = match entidades {
                    Ok(entidades) => entidades,
                    Err(_) => return None,
                };

                if entidades.is_empty() {
                    return None;
                }

                let entidade = entidades.first().unwrap();

                Some(crate::types::SessaoUsuarioAutenticado {
                    usuario_id: usuario.id,
                    usuario_nome: usuario_fe.nome,
                    entidade_sessao: crate::types::SessaoEntidade {
                        id: entidade.id,
                        nome: entidade.nome.clone(),
                    },
                })
            }
            false => None,
        },
        Err(_) => None,
    }
}
