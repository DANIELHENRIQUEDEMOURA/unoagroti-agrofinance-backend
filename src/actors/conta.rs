use crate::{
    models::conta::{Conta, NovaConta},
    types::AgroResult,
};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Conta>")]
pub struct Criar {
    pub entidade_id: i32,
    pub nome: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Conta>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Conta>")]
pub struct Atualizar {
    pub id: i32,
    pub entidade_id: i32,
    pub nome: String,
}

#[derive(Message)]
#[rtype(result = "AgroResult<Conta>")]
pub struct Deletar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Conta>>")]
pub struct Listar {
    pub entidade_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Conta>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::conta::criar(
            &mut conn,
            NovaConta {
                entidade_id: info.entidade_id,
                nome: info.nome,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Conta>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::conta::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Conta>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        crate::services::conta::atualizar(
            &mut conn,
            Conta {
                id: info.id,
                entidade_id: info.entidade_id,
                nome: info.nome,
                deletado_as: None,
            },
        )
    }
}

impl Handler<Deletar> for DbActor {
    type Result = AgroResult<Conta>;

    fn handle(&mut self, info: Deletar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::conta::deletar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Conta>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::conta::listar_da_entidade(&mut conn, info.entidade_id)
    }
}
