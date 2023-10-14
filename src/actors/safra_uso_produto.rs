use crate::models::{
    estoque_produto::{EstoqueProduto, NovoEstoqueProduto},
    safra_uso_produto::{
        NovoSafraUsoProduto, SafraUsoProduto, SafraUsoProdutoContagemPorPraticaAgricola,
        SafraUsoProdutoFE,
    },
};

use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<SafraUsoProduto>")]
pub struct Criar {
    pub safra_id: i32,
    pub pratica_agricola_id: i32,
    pub estoque_id: i32,
    pub produto_id: i32,
    pub descricao: Option<String>,
    pub quantidade: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<SafraUsoProdutoFE>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<SafraUsoProduto>")]
pub struct Atualizar {
    pub id: i32,
    pub safra_id: i32,
    pub pratica_agricola_id: i32,
    pub estoque_id: i32,
    pub produto_id: i32,
    pub descricao: Option<String>,
    pub quantidade: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<SafraUsoProduto>")]
pub struct Deletar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<SafraUsoProdutoFE>>")]
pub struct Listar {
    pub safra_id: i32,
    pub pratica_agricola_id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<SafraUsoProdutoContagemPorPraticaAgricola>>")]
pub struct ContagemPorPeriodoAgricola {
    pub safra_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<SafraUsoProduto>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let lancamento_baixa_estoque = crate::services::estoque_produto::criar(
                &mut t,
                NovoEstoqueProduto {
                    duplicata_detalhe_id: None,
                    estoque_id: info.estoque_id,
                    produto_id: info.produto_id,
                    quantidade: info.quantidade,
                    data: info.data,
                    sinal: -1,
                    lancamento_manual: false,
                },
            );
            let lancamento_baixa_estoque = crate::match_ok_return_err!(lancamento_baixa_estoque);

            crate::services::safra_uso_produto::criar(
                &mut t,
                NovoSafraUsoProduto {
                    safra_id: info.safra_id,
                    pratica_agricola_id: info.pratica_agricola_id,
                    lancamento_baixa_estoque_id: lancamento_baixa_estoque.id,
                    descricao: info.descricao,
                },
            )
        })
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<SafraUsoProdutoFE>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::safra_uso_produto::pegar_fe(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<SafraUsoProduto>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let uso_produto = crate::match_ok_return_err!(
                crate::services::safra_uso_produto::pegar(&mut t, info.id)
            );

            let lancamento_baixa_estoque =
                crate::match_ok_return_err!(crate::services::estoque_produto::pegar(
                    &mut t,
                    uso_produto.lancamento_baixa_estoque_id
                ));
            let _ = crate::match_ok_return_err!(crate::services::estoque_produto::atualizar(
                &mut t,
                EstoqueProduto {
                    id: uso_produto.lancamento_baixa_estoque_id,
                    duplicata_detalhe_id: None,
                    estoque_id: info.estoque_id,
                    produto_id: info.produto_id,
                    quantidade: info.quantidade,
                    data: info.data,
                    sinal: -1,
                    lancamento_manual: false,
                    criado_as: lancamento_baixa_estoque.criado_as
                },
            ));

            crate::services::safra_uso_produto::atualizar(
                &mut t,
                SafraUsoProduto {
                    id: info.id,
                    safra_id: info.safra_id,
                    pratica_agricola_id: info.pratica_agricola_id,
                    lancamento_baixa_estoque_id: lancamento_baixa_estoque.id,
                    descricao: info.descricao,
                },
            )
        })
    }
}

impl Handler<Deletar> for DbActor {
    type Result = QueryResult<SafraUsoProduto>;

    fn handle(&mut self, info: Deletar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| crate::services::safra_uso_produto::deletar(&mut t, info.id))
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<SafraUsoProdutoFE>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::safra_uso_produto::listar_fe(
            &mut conn,
            info.safra_id,
            info.pratica_agricola_id,
        )
    }
}

impl Handler<ContagemPorPeriodoAgricola> for DbActor {
    type Result = QueryResult<Vec<SafraUsoProdutoContagemPorPraticaAgricola>>;

    fn handle(&mut self, info: ContagemPorPeriodoAgricola, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::safra_uso_produto::contagem_por_pratica_agricola(&mut conn, info.safra_id)
    }
}
