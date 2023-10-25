// Converte de uma unidade de medida para outra
// Grama para Kilo | Litro para Mililitro

pub enum UnidadeMassa {
    Grama,
    Kilograma,
    Tonelada,
}

pub enum UnidadeCapacidade {
    Mililitro,
    Litro,
}

pub enum UnidadeComprimento {
    Centimetro,
    Metro,
    Kilometro,
}

// al 2.4 ha
// alRÃO 4.8 ha

pub enum UnidadeMedida {
    Massa(UnidadeMassa),
    Capacidade(UnidadeCapacidade),
    Comprimento(UnidadeComprimento),
}

pub fn buscar(unidade: &str) -> Result<UnidadeMedida, String> {
    if unidade == "G" {
        return Ok(UnidadeMedida::Massa(UnidadeMassa::Grama));
    }
    if unidade == "KG" {
        return Ok(UnidadeMedida::Massa(UnidadeMassa::Kilograma));
    }
    if unidade == "T" {
        return Ok(UnidadeMedida::Massa(UnidadeMassa::Tonelada));
    }
    if unidade == "ML" {
        return Ok(UnidadeMedida::Capacidade(UnidadeCapacidade::Mililitro));
    }
    if unidade == "L" {
        return Ok(UnidadeMedida::Capacidade(UnidadeCapacidade::Litro));
    }
    if unidade == "CM" {
        return Ok(UnidadeMedida::Comprimento(UnidadeComprimento::Centimetro));
    }
    if unidade == "M" {
        return Ok(UnidadeMedida::Comprimento(UnidadeComprimento::Metro));
    }
    if unidade == "KM" {
        return Ok(UnidadeMedida::Comprimento(UnidadeComprimento::Kilometro));
    }

    Err(format!(
        "A unidade de medida '{}' não pode ser localizada",
        unidade
    ))
}

pub fn unidade_medida_vinda_api(unidade: &str) -> Result<UnidadeMedida, String> {
    if unidade == "COMPRIMENTO" {
        return Ok(UnidadeMedida::Comprimento(UnidadeComprimento::Metro));
    }
    if unidade == "CAPACIDADE" {
        return Ok(UnidadeMedida::Capacidade(UnidadeCapacidade::Litro));
    }
    if unidade == "MASSA" {
        return Ok(UnidadeMedida::Massa(UnidadeMassa::Kilograma));
    }

    Err(format!(
        "A unidade de medida '{}' não pode ser localizada",
        unidade
    ))
}

fn bigdecimal_para_i32(valor: bigdecimal::BigDecimal) -> i32 {
    bigdecimal::ToPrimitive::to_i32(&valor).unwrap()
}

fn bigdecimal_multiplicar_e_converte_para_i32(valor: bigdecimal::BigDecimal, multi: i32) -> i32 {
    bigdecimal_para_i32(
        valor * <bigdecimal::BigDecimal as bigdecimal::FromPrimitive>::from_i32(multi).unwrap(),
    )
}

pub fn converter_para_menor_possivel(
    quantidade: bigdecimal::BigDecimal,
    unidade_medida: UnidadeMedida,
) -> i32 {
    match unidade_medida {
        UnidadeMedida::Massa(massa) => match massa {
            UnidadeMassa::Grama => bigdecimal_para_i32(quantidade),
            UnidadeMassa::Kilograma => bigdecimal_multiplicar_e_converte_para_i32(quantidade, 1000),
            UnidadeMassa::Tonelada => {
                bigdecimal_multiplicar_e_converte_para_i32(quantidade, 1000000)
            }
        },
        UnidadeMedida::Capacidade(capacidade) => match capacidade {
            UnidadeCapacidade::Mililitro => bigdecimal_para_i32(quantidade),
            UnidadeCapacidade::Litro => {
                bigdecimal_multiplicar_e_converte_para_i32(quantidade, 1000)
            }
        },
        UnidadeMedida::Comprimento(comprimento) => match comprimento {
            UnidadeComprimento::Centimetro => bigdecimal_para_i32(quantidade),
            UnidadeComprimento::Metro => {
                bigdecimal_multiplicar_e_converte_para_i32(quantidade, 100)
            }
            UnidadeComprimento::Kilometro => {
                bigdecimal_multiplicar_e_converte_para_i32(quantidade, 100000)
            }
        },
    }
}
