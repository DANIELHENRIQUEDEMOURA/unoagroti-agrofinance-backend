use crate::models::tipo::{AtualizarTipo, NovoTipo, Tipo, TipoFE};
use crate::services::tipo::ErroSalvar;
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "Result<Tipo, ErroSalvar>")]
pub struct Criar {
    pub tipo: String,
    pub nome: String,
    pub descricao: Option<String>,
    pub chave: Option<String>,
    pub ordem: Option<i32>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<TipoFE>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "Result<Tipo, ErroSalvar>")]
pub struct Atualizar {
    pub id: i32,
    pub tipo: String,
    pub nome: String,
    pub descricao: Option<String>,
    pub chave: Option<String>,
    pub ordem: Option<i32>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Tipo>")]
pub struct Inativar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<TipoFE>>")]
pub struct Listar {
    pub tipo: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<TipoFE>>")]
pub struct ListarTodos {}

#[derive(Message)]
#[rtype(result = "String")]
pub struct CaminhoArquivo {
    pub id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = Result<Tipo, ErroSalvar>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::criar(
            &mut conn,
            NovoTipo {
                tipo: &info.tipo,
                nome: &info.nome,
                descricao: info.descricao.as_deref(),
                chave: info.chave.as_deref(),
                ordem: info.ordem,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<TipoFE>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = Result<Tipo, ErroSalvar>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::atualizar(
            &mut conn,
            AtualizarTipo {
                id: info.id,
                tipo: &info.tipo,
                nome: &info.nome,
                descricao: info.descricao.as_deref(),
                chave: info.chave.as_deref(),
                ordem: info.ordem,
                deletado_as: None,
            },
        )
    }
}

impl Handler<Inativar> for DbActor {
    type Result = QueryResult<Tipo>;

    fn handle(&mut self, info: Inativar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::inativar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<TipoFE>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::listar(&mut conn, info.tipo.clone())
    }
}

impl Handler<ListarTodos> for DbActor {
    type Result = QueryResult<Vec<TipoFE>>;

    fn handle(&mut self, _: ListarTodos, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::listar_todos(&mut conn)
    }
}

impl Handler<CaminhoArquivo> for DbActor {
    type Result = String;

    fn handle(&mut self, info: CaminhoArquivo, _: &mut Self::Context) -> Self::Result {
        crate::services::tipo::caminho_arquivo(info.id)
    }
}
