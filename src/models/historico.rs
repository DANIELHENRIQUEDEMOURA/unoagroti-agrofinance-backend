use crate::db::schema::historicos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = historicos)]
pub struct Historico {
    pub id: i32,
    pub entidade_id: i32,
    pub nome: String,
    pub nome_sucinto: String,
    pub bancario: bool,
    pub deletado_as: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = historicos)]
pub struct NovoHistorico {
    pub entidade_id: i32,
    pub nome: String,
    pub nome_sucinto: String,
    pub bancario: Option<bool>,
}
