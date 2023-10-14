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

pub type AgroResult<T> = Result<T, AgroError>;
