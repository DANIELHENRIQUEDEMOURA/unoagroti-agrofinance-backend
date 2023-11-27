#[macro_export]
macro_rules! include_query_pagination {
    ($query:expr, $pagination:expr) => {
        $query
            .limit($pagination.per_page().into())
            .offset(($pagination.page() * $pagination.per_page()).into())
    };
}
pub use include_query_pagination;
