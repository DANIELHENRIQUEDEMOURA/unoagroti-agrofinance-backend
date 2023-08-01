use crate::db::schema::conta_bancarias;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = conta_bancarias)]
pub struct ContaBancaria {
    pub id: i32,
    pub entidade_id: i32,
    pub conta_id: i32,
    pub agencia_id: i32,
    pub numero: i32,
    pub digito: i32,
    pub deletado_as: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = conta_bancarias)]
pub struct NovaContaBancaria {
    pub entidade_id: i32,
    pub conta_id: i32,
    pub agencia_id: i32,
    pub numero: i32,
    pub digito: i32,
}
