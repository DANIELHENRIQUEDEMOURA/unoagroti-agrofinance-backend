use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Filter {
    pub(crate) filters: HashMap<u32, u32>,
}

/* impl Filter {
    #[inline]
    pub fn offset(&self) -> u32 {
        self.page * self.per_page
    }

    #[inline]
    pub fn per_page(&self) -> u32 {
        self.per_page
    }

    #[inline]
    pub fn page(&self) -> u32 {
        self.page
    }
} */
