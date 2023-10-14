use std::collections::HashMap;

use crate::Filter;

#[derive(Debug, Clone, Copy)]
pub struct FilterConfig {
    pub(crate) filters_name: &'static str,
}

impl FilterConfig {
    pub(crate) const DEFAULT: Self = FilterConfig {
        filters_name: "filter",
    };

    pub(crate) fn filter(&self) -> Filter {
        Filter {
            filters: HashMap::new(),
        }
    }

    pub(crate) fn parse_filters(&self, key: &str, text: &str) -> HashMap<u32, u32> {
        let aux_key = &key[self.filters_name.len()..key.len()];

        if aux_key.len() == 0 || !(aux_key.starts_with("[") && aux_key.ends_with("]")) {
            // Não passou no formato 'filter[Model.campo]'
            return HashMap::new();
        }

        let key_final = &aux_key[1..aux_key.len() - 1];

        println!("{} {}", key_final, text);
        HashMap::new()
    }

    /// Set query name for `page`, default `"page"`
    pub fn filters_name(mut self, filters_name: &'static str) -> Self {
        self.filters_name = filters_name;
        self
    }
}

impl Filter {
    /// Create [`FilterConfig`] for pagination
    pub fn config() -> FilterConfig {
        FilterConfig::DEFAULT
    }
}
