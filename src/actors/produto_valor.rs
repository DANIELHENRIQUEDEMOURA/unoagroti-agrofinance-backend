use crate::models::produto_valor::{NovoProdutoValor, ProdutoValor};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<ProdutoValor>")]
pub struct Criar {
    pub usuario_id: i32,
    pub produto_id: i32,
    pub cliente_fornecedor_id: Option<i32>,
    pub valor: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<ProdutoValor>")]
pub struct Pegar {
    pub valor_id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<ProdutoValor>")]
pub struct Atualizar {
    pub id: i32,
    pub usuario_id: i32,
    pub produto_id: i32,
    pub cliente_fornecedor_id: Option<i32>,
    pub valor: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<ProdutoValor>")]
pub struct Deletar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<ProdutoValor>>")]
pub struct Listar {
    pub produto_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<ProdutoValor>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto_valor::criar(
            &mut conn,
            NovoProdutoValor {
                usuario_id: info.usuario_id,
                produto_id: info.produto_id,
                cliente_fornecedor_id: info.cliente_fornecedor_id,
                valor: info.valor,
                data: info.data,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<ProdutoValor>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto_valor::pegar(&mut conn, info.valor_id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<ProdutoValor>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto_valor::atualizar(
            &mut conn,
            ProdutoValor {
                id: info.id,
                usuario_id: info.usuario_id,
                produto_id: info.produto_id,
                cliente_fornecedor_id: info.cliente_fornecedor_id,
                valor: info.valor,
                data: info.data,
            },
        )
    }
}

impl Handler<Deletar> for DbActor {
    type Result = QueryResult<ProdutoValor>;

    fn handle(&mut self, info: Deletar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto_valor::deletar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<ProdutoValor>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto_valor::listar(&mut conn, info.produto_id)
    }
}
