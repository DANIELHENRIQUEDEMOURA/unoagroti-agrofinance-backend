use crate::{
    models::{
        pessoa::NovaPessoa,
        pessoa_fisica::{NovaPessoaFisica, PessoaFisicaFE},
    },
    types::{AgroError, AgroResult},
};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "AgroResult<PessoaFisicaFE>")]
pub struct Criar {
    pub nome: String,
    pub sobrenome: String,
    pub cpf: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<PessoaFisicaFE>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "AgroResult<PessoaFisicaFE>")]
pub struct Atualizar {
    pub pessoa_id: i32,
    pub nome: String,
    pub sobrenome: String,
    pub cpf: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<PessoaFisicaFE>>")]
pub struct Listar {}

impl Handler<Criar> for DbActor {
    type Result = AgroResult<PessoaFisicaFE>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let pessoafisica =
                crate::services::pessoa_fisica::pegar_pelo_cpf(&mut t, info.cpf.clone());

            match pessoafisica {
                Ok(_) => {
                    return Err(AgroError::Custom(
                        "CPF já localizado, não pode ser criado novamente",
                    ))
                }
                Err(err) => match err {
                    diesel::result::Error::NotFound => (),
                    _ => return Err(AgroError::Diesel(err)),
                },
            }

            let pessoa = crate::match_ok_return_agro_err!(crate::services::pessoa::criar(
                &mut t,
                NovaPessoa {
                    nome: info.nome,
                    data_nascimento: None,
                },
            ));

            let pessoa_fisica =
                crate::match_ok_return_err!(crate::services::pessoa_fisica::criar(
                    &mut t,
                    NovaPessoaFisica {
                        pessoa_id: pessoa.id,
                        sobrenome: info.sobrenome,
                        cpf: info.cpf,
                    },
                ));

            Ok(PessoaFisicaFE {
                id: pessoa_fisica.id,
                pessoa_id: pessoa.id,
                nome: pessoa.nome,
                sobrenome: pessoa_fisica.sobrenome,
                cpf: pessoa_fisica.cpf,
            })
        })
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = AgroResult<PessoaFisicaFE>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let mut pessoa = crate::match_ok_return_agro_err!(crate::services::pessoa::pegar(
                &mut t,
                info.pessoa_id
            ));

            pessoa.nome = info.nome;

            let pessoa = crate::match_ok_return_agro_err!(crate::services::pessoa::atualizar(
                &mut t, pessoa
            ));

            let mut pessoa_fisica = crate::match_ok_return_agro_err!(
                crate::services::pessoa_fisica::pegar_pelo_pessoa_id(&mut t, info.pessoa_id)
            );

            pessoa_fisica.sobrenome = info.sobrenome;
            pessoa_fisica.cpf = info.cpf;

            let pessoa_fisica = crate::match_ok_return_err!(
                crate::services::pessoa_fisica::atualizar(&mut t, pessoa_fisica)
            );

            Ok(PessoaFisicaFE {
                id: pessoa_fisica.id,
                pessoa_id: pessoa.id,
                nome: pessoa.nome,
                sobrenome: pessoa_fisica.sobrenome,
                cpf: pessoa_fisica.cpf,
            })
        })
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<PessoaFisicaFE>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::pessoa_fisica::pegar_fe(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<PessoaFisicaFE>>;

    fn handle(&mut self, _: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::pessoa_fisica::listar_fe(&mut conn)
    }
}
