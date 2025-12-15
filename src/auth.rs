use std::future::{ready, Ready};
use std::rc::Rc;

use actix_web::dev::{Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::Error;
use futures_util::future::LocalBoxFuture;
use jsonwebtoken::{decode, DecodingKey, Validation};

use crate::routes::Claims;

pub struct JwtMiddleware;

impl<S> Transform<S, ServiceRequest> for JwtMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse, Error = Error> + 'static,
{
    type Response = ServiceResponse;
    type Error = Error;
    type InitError = ();
    type Transform = JwtMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(JwtMiddlewareService {
            service: Rc::new(service),
        }))
    }
}

pub struct JwtMiddlewareService<S> {
    service: Rc<S>,
}

impl<S> Service<ServiceRequest> for JwtMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse, Error = Error> + 'static,
{
    type Response = ServiceResponse;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(
        &self,
        ctx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let svc = self.service.clone();

        Box::pin(async move {
            let auth = match req.headers().get("Authorization") {
                Some(h) => h,
                None => return Err(actix_web::error::ErrorUnauthorized("Falta token")),
            };

            let auth_str = auth.to_str().unwrap_or("");
            if !auth_str.starts_with("Bearer ") {
                return Err(actix_web::error::ErrorUnauthorized("Token inválido"));
            }

            let token = auth_str.trim_start_matches("Bearer ");

            let decoded = decode::<Claims>(
                token,
                &DecodingKey::from_secret("SUPER_SECRETO".as_ref()),
                &Validation::default(),
            );

            if decoded.is_err() {
                return Err(actix_web::error::ErrorUnauthorized("Token inválido"));
            }

            svc.call(req).await
        })
    }
}
