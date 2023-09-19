// Converte de uma unidade de medida para outra
// Grama para Kilo | Litro para Mililitro

enum UnidadeMassa {
    Grama,
    Kilograma,
    Tonelada,
}

enum UnidadeCapacidade {
    Mililitro,
    Litro,
}

enum UnidadeComprimento {
    Centimetro,
    Metro,
    Kilometro,
}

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

pub fn converter_para_menor_possivel(quantidade: i32, unidade_medida: UnidadeMedida) -> i32 {
    match unidade_medida {
        UnidadeMedida::Massa(massa) => match massa {
            UnidadeMassa::Grama => quantidade,
            UnidadeMassa::Kilograma => quantidade * 1000,
            UnidadeMassa::Tonelada => quantidade * 1000000,
        },
        UnidadeMedida::Capacidade(capacidade) => match capacidade {
            UnidadeCapacidade::Mililitro => quantidade,
            UnidadeCapacidade::Litro => quantidade * 1000,
        },
        UnidadeMedida::Comprimento(comprimento) => match comprimento {
            UnidadeComprimento::Centimetro => quantidade,
            UnidadeComprimento::Metro => quantidade * 100,
            UnidadeComprimento::Kilometro => quantidade * 100000,
        },
    }
}
