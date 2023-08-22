use crate::db::schema::usuarios;
use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Selectable, Queryable, Serialize, Deserialize)]
#[diesel(table_name = usuarios)]
pub struct Usuario {
    pub id: i32,
    pub pessoa_id: i32,
    pub login: String,
    pub senha: String,
    pub ultimo_acesso: Option<chrono::NaiveDateTime>,
    pub ultima_mundaca_senha: chrono::NaiveDateTime,
    pub criado_as: chrono::NaiveDateTime,
    pub deletado_as: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = usuarios)]
pub struct NovoUsuario {
    pub pessoa_id: i32,
    pub login: String,
    pub senha: String,
    pub ultima_mundaca_senha: chrono::NaiveDateTime,
}

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = usuarios)]
pub struct UsuarioFE {
    pub id: i32,
    pub nome: String,
    pub login: String,
}