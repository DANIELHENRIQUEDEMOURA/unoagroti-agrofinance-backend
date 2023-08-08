use crate::models::agencia::{Agencia, NovaAgencia};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Agencia>")]
pub struct Criar {
    pub banco_id: i32,
    pub codigo: i32,
    pub digito: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Agencia>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Agencia>")]
pub struct Atualizar {
    pub id: i32,
    pub banco_id: i32,
    pub codigo: i32,
    pub digito: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Agencia>>")]
pub struct Listar {
    pub banco_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Agencia>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::agencia::criar(
            &mut conn,
            NovaAgencia {
                banco_id: info.banco_id,
                codigo: info.codigo,
                digito: info.digito,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Agencia>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::agencia::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Agencia>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::agencia::atualizar(
            &mut conn,
            Agencia {
                id: info.id,
                banco_id: info.banco_id,
                codigo: info.codigo,
                digito: info.digito,
            },
        )
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Agencia>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::agencia::listar(&mut conn, info.banco_id)
    }
}
