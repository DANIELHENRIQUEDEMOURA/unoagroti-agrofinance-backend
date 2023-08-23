use crate::models::caixa::{Caixa, NovoCaixa};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Caixa>")]
pub struct Criar {
    pub conta_id: i32,
    pub entidade_id: i32,
    pub nome: String,
    pub data: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Caixa>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Caixa>")]
pub struct Atualizar {
    pub id: i32,
    pub conta_id: i32,
    pub nome: String,
    pub data: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Caixa>>")]
pub struct Listar {
    pub entidade_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Caixa>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::caixa::criar(
            &mut conn,
            NovoCaixa {
                conta_id: info.conta_id,
                entidade_id: info.entidade_id,
                nome: info.nome,
                data: info.data,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Caixa>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::caixa::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Caixa>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        let caixa = crate::services::caixa::pegar(&mut conn, info.id);
        let mut caixa = match caixa {
            Ok(caixa) => caixa,
            Err(err) => return Err(err),
        };

        caixa.conta_id = info.conta_id;
        caixa.nome = info.nome;
        caixa.data = info.data;

        crate::services::caixa::atualizar(&mut conn, caixa)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Caixa>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::caixa::listar_da_entidade(&mut conn, info.entidade_id)
    }
}
