use crate::models::{
    estoque_produto::NovoEstoqueProduto,
    safra_uso_produto::{NovoSafraUsoProduto, SafraUsoProduto},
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
    pub quantidade: i32,
    pub unidade_medida: String,
    pub data: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<SafraUsoProduto>>")]
pub struct Listar {
    pub safra_id: i32,
    pub pratica_agricola_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<SafraUsoProduto>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let unidade_medida = crate::services::unidade_medida::buscar(&info.unidade_medida);
            let unidade_medida = match unidade_medida {
                Ok(unidade_medida) => unidade_medida,
                Err(_) => todo!(),
            };

            let quantidade = crate::services::unidade_medida::converter_para_menor_possivel(
                info.quantidade,
                unidade_medida,
            );

            let lancamento_baixa_estoque = crate::services::estoque_produto::criar(
                &mut t,
                NovoEstoqueProduto {
                    duplicata_detalhe_id: None,
                    estoque_id: info.estoque_id,
                    produto_id: info.produto_id,
                    quantidade,
                    data: info.data,
                    sinal: -1,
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

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<SafraUsoProduto>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::safra_uso_produto::listar(
            &mut conn,
            info.safra_id,
            info.pratica_agricola_id,
        )
    }
}
