use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SessaoEntidade {
    pub id: i32,
    pub nome: String,
}

#[derive(Serialize)]
pub struct SessaoUsuarioAutenticado {
    pub usuario_id: i32,
    pub usuario_nome: String,
    pub entidade_sessao: SessaoEntidade,
}

#[derive(Debug)]
pub enum AgroError {
    Diesel(diesel::result::Error),
    Custom(&'static str),
}

impl From<diesel::result::Error> for AgroError {
    fn from(error: diesel::result::Error) -> Self {
        AgroError::Diesel(error)
    }
}

pub type AgroResult<T> = Result<T, AgroError>;

#[derive(Debug, Serialize)]
pub struct PaginateData<T> {
    pub dados: T,
    pub total_registros: i64,
}

pub type PaginateResult<T> = Result<PaginateData<T>, diesel::result::Error>;
