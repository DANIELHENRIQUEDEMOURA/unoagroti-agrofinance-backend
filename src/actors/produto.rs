use crate::models::produto::{NovoProduto, Produto};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Produto>")]
pub struct Criar {
    pub tipo_id: i32,
    pub nome: String,
    pub descricao: Option<String>,
    pub quantidade: i32,
    pub unidade_medida: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Produto>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Produto>")]
pub struct Atualizar {
    pub id: i32,
    pub tipo_id: i32,
    pub nome: String,
    pub descricao: Option<String>,
    pub quantidade: i32,
    pub unidade_medida: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Produto>>")]
pub struct Listar {}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Produto>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::criar(
            &mut conn,
            NovoProduto {
                tipo_id: info.tipo_id,
                nome: info.nome,
                descricao: info.descricao,
                quantidade: info.quantidade,
                unidade_medida: info.unidade_medida,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Produto>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Produto>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::atualizar(
            &mut conn,
            Produto {
                id: info.id,
                tipo_id: info.tipo_id,
                nome: info.nome,
                descricao: info.descricao,
                quantidade: info.quantidade,
                unidade_medida: info.unidade_medida,
            },
        )
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Produto>>;

    fn handle(&mut self, _: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::listar(&mut conn)
    }
}
