use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SessaoEntidade {
    pub id: i32,
    pub nome: String,
}

pub struct SessaoUsuarioAutenticado {
    pub usuario_id: i32,
    pub entidade_sessao: SessaoEntidade,
}
