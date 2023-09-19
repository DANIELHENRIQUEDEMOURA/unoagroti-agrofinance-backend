use crate::models::{
    produto::{NovoProduto, Produto},
    tipo::Tipo,
};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Produto>")]
pub struct Criar {
    pub tipo_id: i32,
    pub unidade_medida_id: i32,
    pub nome: String,
    pub descricao: Option<String>,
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
    pub unidade_medida_id: i32,
    pub nome: String,
    pub descricao: Option<String>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Produto>>")]
pub struct Listar {}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Produto>>")]
pub struct ListarDoTipo {
    pub tipo: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Tipo>>")]
pub struct ListarTipos {}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Tipo>>")]
pub struct ListarUnidadesMedida {}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Produto>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::criar(
            &mut conn,
            NovoProduto {
                tipo_id: info.tipo_id,
                unidade_medida_id: info.unidade_medida_id,
                nome: info.nome,
                descricao: info.descricao,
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
                unidade_medida_id: info.unidade_medida_id,
                nome: info.nome,
                descricao: info.descricao,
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

impl Handler<ListarDoTipo> for DbActor {
    type Result = QueryResult<Vec<Produto>>;

    fn handle(&mut self, info: ListarDoTipo, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        let tipo = crate::services::tipo::pegar_pelo_tipo_chave(
            &mut conn,
            "PRODUTO_TIPO".to_string(),
            info.tipo.clone(),
        );
        let tipo = crate::match_ok_return_err!(tipo);

        crate::services::produto::listar_do_tipo(&mut conn, tipo.id)
    }
}

impl Handler<ListarTipos> for DbActor {
    type Result = QueryResult<Vec<Tipo>>;

    fn handle(&mut self, _: ListarTipos, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::listar(&mut conn, "PRODUTO_TIPO".to_string())
    }
}

impl Handler<ListarUnidadesMedida> for DbActor {
    type Result = QueryResult<Vec<Tipo>>;

    fn handle(&mut self, _: ListarUnidadesMedida, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::listar(&mut conn, "UNIDADE_MEDIDA".to_string())
    }
}
