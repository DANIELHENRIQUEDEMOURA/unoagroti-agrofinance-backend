use crate::{
    models::estoque_produto::{EstoqueProduto, EstoqueProdutoFE, NovoEstoqueProduto},
    types::PaginateResult,
};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<EstoqueProduto>")]
pub struct Criar {
    pub estoque_id: i32,
    pub produto_id: i32,
    pub quantidade: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
    pub sinal: i16,
}

#[derive(Message)]
#[rtype(result = "QueryResult<EstoqueProdutoFE>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<EstoqueProduto>")]
pub struct Atualizar {
    pub id: i32,
    pub estoque_id: i32,
    pub produto_id: i32,
    pub quantidade: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
    pub sinal: i16,
}

#[derive(Message)]
#[rtype(result = "QueryResult<EstoqueProduto>")]
pub struct Deletar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "PaginateResult<Vec<EstoqueProdutoFE>>")]
pub struct Paginacao {
    pub estoque_id: i32,
    pub pagination: actix_web_pagination::Pagination,
    pub filtros: PaginacaoFiltros,
}

pub struct PaginacaoFiltros {
    pub produto: Option<String>,
    pub quantidade: Option<bigdecimal::BigDecimal>,
    pub data: Option<chrono::NaiveDate>,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<EstoqueProduto>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        crate::services::estoque_produto::criar(
            &mut conn,
            NovoEstoqueProduto {
                duplicata_detalhe_id: None,
                estoque_id: info.estoque_id,
                produto_id: info.produto_id,
                quantidade: info.quantidade,
                data: info.data,
                sinal: info.sinal,
                lancamento_manual: true,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<EstoqueProdutoFE>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::estoque_produto::pegar_fe(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<EstoqueProduto>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        let mut estoque_produto = crate::match_ok_return_err!(
            crate::services::estoque_produto::pegar(&mut conn, info.id)
        );

        estoque_produto.estoque_id = info.estoque_id;
        estoque_produto.produto_id = info.produto_id;
        estoque_produto.quantidade = info.quantidade;
        estoque_produto.data = info.data;
        estoque_produto.sinal = info.sinal;

        crate::services::estoque_produto::atualizar(&mut conn, estoque_produto)
    }
}

impl Handler<Deletar> for DbActor {
    type Result = QueryResult<EstoqueProduto>;

    fn handle(&mut self, info: Deletar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::estoque_produto::deletar(&mut conn, info.id)
    }
}

impl Handler<Paginacao> for DbActor {
    type Result = PaginateResult<Vec<EstoqueProdutoFE>>;

    fn handle(&mut self, info: Paginacao, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        crate::services::estoque_produto::listar_fe_no_estoque_id(
            &mut conn,
            info.estoque_id,
            info.pagination,
            info.filtros.produto,
            info.filtros.quantidade,
            info.filtros.data,
        )
    }
}
