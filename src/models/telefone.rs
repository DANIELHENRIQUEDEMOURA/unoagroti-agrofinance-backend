use crate::db::schema::telefones;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = telefones)]
pub struct Telefone {
    pub id: i32,
    pub pessoa_id: i32,
    pub numero_com_ddd: String,
    pub eh_principal: bool,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = telefones)]
pub struct NovoTelefone {
    pub pessoa_id: i32,
    pub numero_com_ddd: String,
    pub eh_principal: Option<bool>,
}
