use crate::models::pessoa::NovaPessoa;
use crate::models::telefone::{InfoNovoTelefone, NovoTelefone};
use crate::models::usuario::{NovoUsuario, Usuario, UsuarioFE};
use crate::models::usuario_configuracao::{NovaUsuarioConfiguracao, UsuarioConfiguracao};
use crate::models::usuario_entidade::NovoUsuarioEntidade;
use crate::services::usuario::{hash_senha, ErroSalvar};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "Result<Usuario, ErroSalvar>")]
pub struct Criar {
    pub entidade_id: i32,
    pub nome: String,
    pub login: String,
    pub senha: String,
    pub telefone: Option<InfoNovoTelefone>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<UsuarioFE>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "Result<Usuario, ErroSalvar>")]
pub struct Atualizar {
    pub id: i32,
    pub nome: String,
    pub login: String,
    pub senha: String,
    pub telefone: Option<InfoNovoTelefone>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Usuario>")]
pub struct Inativar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<UsuarioFE>>")]
pub struct Listar {
    pub entidade_id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<UsuarioConfiguracao>")]
pub struct UsuarioConfiguracaoSalvar {
    pub usuario_id: i32,
    pub chave: String,
    pub valor: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<UsuarioConfiguracao>>")]
pub struct UsuarioConfiguracaoListar {
    pub usuario_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = Result<Usuario, ErroSalvar>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let pessoa = crate::services::pessoa::criar(
                &mut t,
                NovaPessoa {
                    nome: info.nome,
                    data_nascimento: None,
                },
            );
            let pessoa = match pessoa {
                Ok(pessoa) => pessoa,
                Err(err) => return Err(ErroSalvar::OutroErro(err)),
            };

            let _ = match info.telefone {
                Some(telefone) => {
                    let telefone = crate::services::telefone::salvar(
                        &mut t,
                        NovoTelefone {
                            pessoa_id: pessoa.id,
                            numero_com_ddd: telefone.numero_com_ddd,
                            eh_principal: telefone.eh_principal,
                        },
                    );
                    let _ = match telefone {
                        Ok(telefone) => telefone,
                        Err(err) => return Err(ErroSalvar::OutroErro(err)),
                    };
                }
                None => {}
            };

            let usuario = crate::services::usuario::criar(
                &mut t,
                NovoUsuario {
                    pessoa_id: pessoa.id,
                    login: info.login,
                    senha: crate::services::usuario::hash_senha(info.senha),
                    ultima_mundaca_senha: chrono::offset::Utc::now().naive_utc(),
                },
            );
            let usuario = crate::match_ok_return_err!(usuario);

            let vinc_entidade = crate::services::usuario_entidade::criar(
                &mut t,
                NovoUsuarioEntidade {
                    usuario_id: usuario.id,
                    entidade_id: info.entidade_id,
                },
            );

            let _ = match vinc_entidade {
                Ok(vinc_entidade) => vinc_entidade,
                Err(err) => return Err(ErroSalvar::OutroErro(err)),
            };

            Ok(usuario)
        })
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<UsuarioFE>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::usuario::pegar_fe(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = Result<Usuario, ErroSalvar>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let usuario = crate::services::usuario::pegar(&mut t, info.id);
            let mut usuario = match usuario {
                Ok(usuario) => usuario,
                Err(err) => return Err(ErroSalvar::OutroErro(err)),
            };

            let pessoa = crate::services::pessoa::pegar(&mut t, usuario.pessoa_id);
            let mut pessoa = match pessoa {
                Ok(pessoa) => pessoa,
                Err(err) => return Err(ErroSalvar::OutroErro(err)),
            };

            let _ = match info.telefone {
                Some(telefone) => {
                    let telefone = crate::services::telefone::salvar(
                        &mut t,
                        NovoTelefone {
                            pessoa_id: pessoa.id,
                            numero_com_ddd: telefone.numero_com_ddd,
                            eh_principal: telefone.eh_principal,
                        },
                    );
                    let _ = match telefone {
                        Ok(telefone) => telefone,
                        Err(err) => return Err(ErroSalvar::OutroErro(err)),
                    };
                }
                None => {}
            };

            pessoa.nome = info.nome.clone();

            usuario.login = info.login.clone();
            usuario.senha = hash_senha(info.senha.clone());

            let result_pessoa = crate::services::pessoa::atualizar(&mut t, pessoa);
            match result_pessoa {
                Ok(_) => {}
                Err(err) => return Err(ErroSalvar::OutroErro(err)),
            };

            crate::services::usuario::atualizar(&mut t, usuario)
        })
    }
}

impl Handler<Inativar> for DbActor {
    type Result = QueryResult<Usuario>;

    fn handle(&mut self, info: Inativar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::usuario::inativar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<UsuarioFE>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        let usuarios_com_pessoas =
            crate::services::usuario::listar_com_pessoa_da_entidade(&mut conn, info.entidade_id);
        match usuarios_com_pessoas {
            Ok(usuarios_com_pessoas) => {
                let mut usuarios_fe: Vec<UsuarioFE> = vec![];
                for up in usuarios_com_pessoas {
                    usuarios_fe.push(UsuarioFE {
                        id: up.0.id,
                        nome: up.1.nome,
                        login: up.0.login,
                    })
                }
                Ok(usuarios_fe)
            }
            Err(err) => Err(err),
        }
    }
}

impl Handler<UsuarioConfiguracaoSalvar> for DbActor {
    type Result = QueryResult<UsuarioConfiguracao>;

    fn handle(&mut self, info: UsuarioConfiguracaoSalvar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        return crate::services::usuario_configuracao::salvar(
            &mut conn,
            NovaUsuarioConfiguracao {
                usuario_id: info.usuario_id,
                chave: info.chave,
                valor: info.valor,
            },
        );
    }
}

impl Handler<UsuarioConfiguracaoListar> for DbActor {
    type Result = QueryResult<Vec<UsuarioConfiguracao>>;

    fn handle(&mut self, info: UsuarioConfiguracaoListar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::usuario_configuracao::listar(&mut conn, info.usuario_id)
    }
}
