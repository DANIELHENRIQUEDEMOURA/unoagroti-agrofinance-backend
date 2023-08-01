use crate::db::schema::emails;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = emails)]
pub struct Email {
    pub id: i32,
    pub pessoa_id: i32,
    pub email: String,
    pub eh_principal: bool,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = emails)]
pub struct NovoEmail {
    pub pessoa_id: i32,
    pub email: String,
    pub eh_principal: Option<bool>,
}
