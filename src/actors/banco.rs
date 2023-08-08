use crate::models::banco::{Banco, NovoBanco};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Banco>")]
pub struct Criar {
    pub codigo: i32,
    pub nome: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Banco>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Banco>")]
pub struct Atualizar {
    pub id: i32,
    pub codigo: i32,
    pub nome: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Banco>>")]
pub struct Listar {}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Banco>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::banco::criar(
            &mut conn,
            NovoBanco {
                codigo: info.codigo,
                nome: info.nome,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Banco>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::banco::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Banco>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::banco::atualizar(
            &mut conn,
            Banco {
                id: info.id,
                codigo: info.codigo,
                nome: info.nome,
            },
        )
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Banco>>;

    fn handle(&mut self, _: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::banco::listar(&mut conn)
    }
}
