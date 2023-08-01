use crate::db::schema::usuario_configuracoes;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = usuario_configuracoes)]
pub struct UsuarioConfiguracao {
    pub usuario_id: i32,
    pub chave: String,
    pub valor: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = usuario_configuracoes)]
pub struct NovaUsuarioConfiguracao {
    pub usuario_id: i32,
    pub chave: String,
    pub valor: String,
}
