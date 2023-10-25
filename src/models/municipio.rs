use crate::db::schema::municipios;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct Municipio {
    pub id: i32,
    pub estado_id: i32,
    pub nome: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = municipios)]
pub struct NovoMunicipio {
    pub estado_id: i32,
    pub nome: String,
}

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct MunicipioFE {
    pub id: i32,
    pub estado_id: i32,
    pub estado_sigla: String,
    pub nome: String,
}
