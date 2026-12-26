//! Provides a simple mechanism of routing

use cinis_http_core::Method;
use cinis_http_core::request::Request;
use cinis_http_core::response::{Response, StatusCode};

use std::collections::HashMap;
use std::sync::Arc;

use crate::path_parameter::path_parameters;

mod matching;
mod path_parameter;

/// Represents a target route
#[allow(missing_debug_implementations)]
pub struct Route {
    /// The target resource.
    pub target: String,
    /// The HTTP method.
    pub method: Method,
    /// The handle
    #[allow(clippy::type_complexity)]
    pub handle: Arc<dyn Fn(&Request, HashMap<String, String>) -> Response + Send + Sync + 'static>,
}

/// The Router
#[allow(missing_debug_implementations)]
pub struct Router {
    routes: Vec<Route>,
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

impl Router {
    /// Creates a new instance of [`Router`].
    pub fn new() -> Self {
        Self { routes: Vec::new() }
    }

    /// Registers a new [`Route`] in the [`Router`].
    fn register_route<F>(&mut self, target: &str, method: &str, handle: F)
    where
        F: Fn(&Request, HashMap<String, String>) -> Response + 'static,
        F: Send + Sync,
    {
        self.routes.push(Route {
            target: target.to_string(),
            method: Method::to_method(method).unwrap(),
            handle: Arc::new(handle),
        });
    }

    /// Match the request againts a route.
    pub fn match_route(&self, request: &Request) -> Response {
        let target = request.request_line().target();
        let matched_routes = self
            .routes
            .iter()
            .filter(|r| matching::is_target(&r.target, target))
            .collect::<Vec<&Route>>();

        if matched_routes.is_empty() {
            let mut response = Response::default();

            response.set_status(StatusCode::NotFound);
            response.set_body(b"Not Found");

            return response;
        }

        for route in &matched_routes {
            let params = path_parameters(&route.target, target);

            if route.method == request.request_line().method() {
                return (route.handle)(request, params);
            }
        }

        let methods: Vec<&str> = matched_routes.iter().map(|r| r.method.to_str()).collect();
        let mut response = Response::default();

        response.set_status(StatusCode::MethodNotAllowed);
        response
            .headers_mut()
            .insert_header_values(("Allow", methods));
        response.set_body(b"Method Not Allowed");

        response
    }

    /// Registers a new `GET` endpoint to the routing.
    pub fn get<T>(&mut self, uri: &str, handle: T)
    where
        T: Fn(&Request, HashMap<String, String>) -> Response + 'static + Sync + Send,
    {
        self.register_route(uri, "GET", handle);
    }

    /// Register a new `HEAD` endpoint to the router.
    pub fn head<T>(&mut self, target: &str, handle: T)
    where
        T: Fn(&Request, HashMap<String, String>) -> Response + 'static + Sync + Send,
    {
        self.register_route(target, "HEAD", handle);
    }

    pub fn post<T>(&mut self, target: &str, handle: T)
    where
        T: Fn(&Request, HashMap<String, String>) -> Response + 'static + Sync + Send,
    {
        self.register_route(target, "POST", handle);
    }

    pub fn delete<T>(&mut self, target: &str, handle: T)
    where
        T: Fn(&Request, HashMap<String, String>) -> Response + 'static + Sync + Send,
    {
        self.register_route(target, "DELETE", handle);
    }

    pub fn patch<T>(&mut self, target: &str, handle: T)
    where
        T: Fn(&Request, HashMap<String, String>) -> Response + 'static + Sync + Send,
    {
        self.register_route(target, "PATCH", handle);
    }
}

#[cfg(test)]
mod router {
    use super::*;

    use cinis_http_core::headers::Header;
    use cinis_http_core::request::RequestLine;

    #[test]
    fn router_match() {
        let req_line = RequestLine::new(
            cinis_http_core::request::HttpVersion::V1_1,
            Method::GET,
            "/test",
        );
        let request = Request::build(req_line, Header::new(), Vec::new());
        let mut router = Router::new();

        router.get("/test", |_, _| Response::default());

        let res = router.match_route(&request);
        assert_eq!(res.status().code(), 200);
    }

    #[test]
    fn router_not_found() {
        let req_line = RequestLine::new(
            cinis_http_core::request::HttpVersion::V1_1,
            Method::GET,
            "/ops",
        );
        let request = Request::build(req_line, Header::new(), Vec::new());
        let mut router = Router::new();

        router.get("/test", |_, _| Response::default());

        let res = router.match_route(&request);
        assert_eq!(res.status().code(), 404);
    }

    #[test]
    fn router_with_multiples_methods_works() {
        let req_line = RequestLine::new(
            cinis_http_core::request::HttpVersion::V1_1,
            Method::HEAD,
            "/test",
        );
        let request = Request::build(req_line, Header::new(), Vec::new());
        let mut router = Router::new();

        router.get("/test", |_, _| Response::default());
        router.head("/test", |_, _| Response::default());

        let res = router.match_route(&request);
        assert_eq!(res.status().code(), 200);
    }

    #[test]
    fn params_match() {
        let req_line = RequestLine::new(
            cinis_http_core::request::HttpVersion::V1_1,
            Method::GET,
            "/test/50",
        );

        let request = Request::build(req_line, Header::new(), Vec::new());
        let mut router = Router::new();

        router.get("/test/:id", |_, params| {
            assert_eq!(params.get("id").unwrap(), "50");

            Response::default()
        });

        let res = router.match_route(&request);
        assert_eq!(res.status().code(), 200);
    }
}
