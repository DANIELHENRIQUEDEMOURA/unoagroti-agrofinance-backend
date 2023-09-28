use crate::db::schema::duplicata_detalhes;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = duplicata_detalhes)]
pub struct DuplicataDetalhe {
    pub id: i32,
    pub duplicata_id: i32,
    pub produto_id: i32,
}

#[derive(Debug, Insertable, Serialize, Deserialize)]
#[diesel(table_name = duplicata_detalhes)]
pub struct NovoDuplicataDetalhe {
    pub duplicata_id: i32,
    pub produto_id: i32,
}
