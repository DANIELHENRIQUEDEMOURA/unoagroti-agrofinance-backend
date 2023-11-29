use crate::{models::fazenda::{Fazenda, NovaFazenda}, types::AgroResult};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Fazenda>")]
pub struct Criar {
    pub responsavel_id: i32,
    pub nome: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Fazenda>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Fazenda>")]
pub struct Atualizar {
    pub id: i32,
    pub responsavel_id: i32,
    pub nome: String,
}

#[derive(Message)]
#[rtype(result = "AgroResult<Fazenda>")]
pub struct Deletar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Fazenda>>")]
pub struct Listar {}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Fazenda>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        crate::services::fazenda::criar(
            &mut conn,
            NovaFazenda {
                responsavel_id: info.responsavel_id,
                nome: info.nome,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Fazenda>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::fazenda::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Fazenda>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::fazenda::atualizar(
            &mut conn,
            Fazenda {
                id: info.id,
                responsavel_id: info.responsavel_id,
                nome: info.nome,
            },
        )
    }
}

impl Handler<Deletar> for DbActor {
    type Result = AgroResult<Fazenda>;

    fn handle(&mut self, info: Deletar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::fazenda::deletar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Fazenda>>;

    fn handle(&mut self, _: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::fazenda::listar(&mut conn)
    }
}
