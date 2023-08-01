use crate::db::schema::municipios;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = municipios)]
pub struct Municipio {
    pub id: i32,
    pub estado_id: i32,
    pub nome: String,
    pub codigo_ibge: i32,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = municipios)]
pub struct NovoMunicipio {
    pub estado_id: i32,
    pub nome: String,
    pub codigo_ibge: i32,
}
