use crate::models::operacao::{NovaOperacao, Operacao};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Operacao>")]
pub struct Criar {
    pub operacao_origem_id: Option<i32>,
    pub entidade_id: i32,
    pub forma_gerar_numeracao_id: i32,
    pub nome: String,
    pub integrar_financeiro: Option<bool>,
    pub invisivel: Option<bool>,
    pub gerar_historico: Option<bool>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Operacao>>")]
pub struct Listar {}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Operacao>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::operacao::criar(
            &mut conn,
            NovaOperacao {
                operacao_origem_id: info.operacao_origem_id,
                entidade_id: info.entidade_id,
                forma_gerar_numeracao_id: info.forma_gerar_numeracao_id,
                nome: info.nome,
                integrar_financeiro: info.integrar_financeiro,
                invisivel: info.invisivel,
                gerar_historico: info.gerar_historico,
            },
        )
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Operacao>>;

    fn handle(&mut self, _: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::operacao::listar(&mut conn)
    }
}
