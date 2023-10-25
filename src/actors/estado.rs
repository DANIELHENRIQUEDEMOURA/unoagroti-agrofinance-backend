use crate::models::estado::{Estado, NovoEstado};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Estado>")]
pub struct Criar {
    pub nome: String,
    pub sigla: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Estado>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Estado>")]
pub struct Atualizar {
    pub id: i32,
    pub nome: String,
    pub sigla: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Estado>>")]
pub struct Listar {}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Estado>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::estado::criar(
            &mut conn,
            NovoEstado {
                nome: info.nome.clone(),
                sigla: info.sigla.clone(),
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Estado>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::estado::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Estado>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::estado::atualizar(
            &mut conn,
            Estado {
                id: info.id,
                nome: info.nome.clone(),
                sigla: info.sigla.clone(),
            },
        )
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Estado>>;

    fn handle(&mut self, _: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::estado::listar(&mut conn)
    }
}
