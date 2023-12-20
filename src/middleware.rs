use std::future::{ready, Ready};

use actix_session::SessionExt;
use actix_web::{
    body::EitherBody,
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpResponse,
};
use futures::future::LocalBoxFuture;

pub struct ChackLogin;

impl<S, B> Transform<S, ServiceRequest> for ChackLogin
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = ChackLoginMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(ChackLoginMiddleware { service }))
    }
}

pub struct ChackLoginMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for ChackLoginMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        const PUBLIC_URLS: [&str; 2] = ["/entrar", "/estou_logado"];
        let session = req.get_session();

        // let millis = std::time::Duration::from_millis(500);
        // std::thread::sleep(millis);

        if let Ok(Some(_usuario_id)) = session.get::<i32>("usuario_id") {
            // TODO: Válidar que o usuário tem permissão

            let fut = self.service.call(req);
            return Box::pin(async move {
                // forwarded responses map to "left" body
                fut.await.map(ServiceResponse::map_into_left_body)
            });
        }

        if !PUBLIC_URLS.contains(&req.path()) {
            let (request, _pl) = req.into_parts();

            let response = HttpResponse::Unauthorized()
                .finish()
                // constructed responses map to "right" body
                .map_into_right_body();

            return Box::pin(async { Ok(ServiceResponse::new(request, response)) });
        }

        let fut = self.service.call(req);
        Box::pin(async move {
            // forwarded responses map to "left" body
            fut.await.map(ServiceResponse::map_into_left_body)
        })
    }
}
