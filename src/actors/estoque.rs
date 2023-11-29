use crate::{
    models::estoque::{Estoque, NovoEstoque},
    types::AgroResult,
};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Estoque>")]
pub struct Criar {
    pub entidade_id: i32,
    pub nome: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Estoque>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Estoque>")]
pub struct Atualizar {
    pub id: i32,
    pub nome: String,
}

#[derive(Message)]
#[rtype(result = "AgroResult<Estoque>")]
pub struct Deletar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Estoque>>")]
pub struct Listar {
    pub entidade_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Estoque>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::estoque::criar(
            &mut conn,
            NovoEstoque {
                entidade_id: info.entidade_id,
                nome: info.nome,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Estoque>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::estoque::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Estoque>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        let estoque = crate::services::estoque::pegar(&mut conn, info.id);
        let mut estoque = crate::match_ok_return_err!(estoque);

        estoque.nome = info.nome;

        crate::services::estoque::atualizar(&mut conn, estoque)
    }
}

impl Handler<Deletar> for DbActor {
    type Result = AgroResult<Estoque>;

    fn handle(&mut self, info: Deletar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::estoque::deletar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Estoque>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::estoque::listar_da_entidade(&mut conn, info.entidade_id)
    }
}
