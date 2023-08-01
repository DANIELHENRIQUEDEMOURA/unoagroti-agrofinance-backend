use crate::db::schema::usuario_entidades;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = usuario_entidades)]
pub struct UsuarioEntidade {
    pub usuario_id: i32,
    pub entidade_id: i32,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = usuario_entidades)]
pub struct NovoUsuarioEntidade {
    pub usuario_id: i32,
    pub entidade_id: i32,
}
