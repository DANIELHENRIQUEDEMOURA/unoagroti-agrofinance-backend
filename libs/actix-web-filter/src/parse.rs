use super::filter::Filter;
use super::filter_config::FilterConfig;

use actix_web::dev;
use actix_web::web;
use actix_web::FromRequest;
use actix_web::HttpRequest;
use futures_util::future;

impl FromRequest for Filter {
    type Error = actix_web::Error;

    type Future = future::Ready<actix_web::Result<Self>>;

    fn from_request(req: &HttpRequest, _payload: &mut dev::Payload) -> Self::Future {
        future::ready(Filter::parse(req))
    }

    fn extract(req: &HttpRequest) -> Self::Future {
        Self::from_request(req, &mut dev::Payload::None)
    }
}

impl Filter {
    pub(crate) fn parse(req: &HttpRequest) -> actix_web::Result<Filter> {
        let config = req.app_data_resolved().unwrap_or(&FilterConfig::DEFAULT);

        let mut it = config.filter();
        form_urlencoded::parse(req.query_string().as_bytes()).for_each(|(k, v)| {
            if k.starts_with(config.filters_name) {
                it.filters = config.parse_filters(&k, &v) as _;
            }
        });

        Ok(it)
    }
}

trait HttpRequestExt {
    fn app_data_resolved<T: 'static>(&self) -> Option<&T>;
}

impl HttpRequestExt for HttpRequest {
    fn app_data_resolved<T: 'static>(&self) -> Option<&T> {
        self.app_data()
            .or_else(|| self.app_data::<web::Data<T>>().map(|it| it.as_ref()))
    }
}
