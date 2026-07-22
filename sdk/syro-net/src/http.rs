//! HTTP client and server for Syro OS applications
//!
//! This module provides HTTP functionality including:
//! - HTTP client (GET, POST, PUT, DELETE, etc.)
//! - HTTP request and response handling
//! - Headers
//! - Status codes
//! - URL parsing

use crate::{NetResult, NetError, IpAddress, resolve_hostname};
use crate::socket::TcpStream;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::collections::BTreeMap;

/// HTTP method
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    /// GET method
    Get,
    /// POST method
    Post,
    /// PUT method
    Put,
    /// DELETE method
    Delete,
    /// HEAD method
    Head,
    /// OPTIONS method
    Options,
    /// PATCH method
    Patch,
    /// CONNECT method
    Connect,
    /// TRACE method
    Trace,
}

impl HttpMethod {
    /// Get the method as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
            Self::Patch => "PATCH",
            Self::Connect => "CONNECT",
            Self::Trace => "TRACE",
        }
    }

    /// Parse a method from a string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "GET" => Some(Self::Get),
            "POST" => Some(Self::Post),
            "PUT" => Some(Self::Put),
            "DELETE" => Some(Self::Delete),
            "HEAD" => Some(Self::Head),
            "OPTIONS" => Some(Self::Options),
            "PATCH" => Some(Self::Patch),
            "CONNECT" => Some(Self::Connect),
            "TRACE" => Some(Self::Trace),
            _ => None,
        }
    }
}

/// HTTP headers
#[derive(Debug, Clone)]
pub struct HttpHeaders {
    headers: BTreeMap<String, String>,
}

impl HttpHeaders {
    /// Create new empty headers
    pub fn new() -> Self {
        Self {
            headers: BTreeMap::new(),
        }
    }

    /// Add a header
    pub fn add(&mut self, name: &str, value: &str) {
        self.headers.insert(name.to_string(), value.to_string());
    }

    /// Get a header value
    pub fn get(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(|s| s.as_str())
    }

    /// Remove a header
    pub fn remove(&mut self, name: &str) -> Option<String> {
        self.headers.remove(name)
    }

    /// Check if a header exists
    pub fn contains(&self, name: &str) -> bool {
        self.headers.contains_key(name)
    }

    /// Get all headers
    pub fn all(&self) -> &BTreeMap<String, String> {
        &self.headers
    }

    /// Get the number of headers
    pub fn len(&self) -> usize {
        self.headers.len()
    }

    /// Check if there are any headers
    pub fn is_empty(&self) -> bool {
        self.headers.is_empty()
    }

    /// Clear all headers
    pub fn clear(&mut self) {
        self.headers.clear();
    }

    /// Parse headers from a string
    pub fn parse(data: &str) -> Self {
        let mut headers = Self::new();
        for line in data.lines() {
            if let Some(colon_pos) = line.find(':') {
                let name = line[..colon_pos].trim();
                let value = line[colon_pos + 1..].trim();
                headers.add(name, value);
            }
        }
        headers
    }

    /// Format headers as a string
    pub fn to_string(&self) -> String {
        let mut s = String::new();
        for (name, value) in &self.headers {
            s.push_str(&format!("{}: {}\r\n", name, value));
        }
        s
    }
}

impl Default for HttpHeaders {
    fn default() -> Self {
        Self::new()
    }
}

/// HTTP status code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpStatus {
    /// Status code
    pub code: u16,
    /// Status message
    pub message: &'static str,
}

impl HttpStatus {
    /// Create a new status
    pub const fn new(code: u16, message: &'static str) -> Self {
        Self { code, message }
    }

    /// OK (200)
    pub const OK: Self = Self::new(200, "OK");
    /// Created (201)
    pub const CREATED: Self = Self::new(201, "Created");
    /// Accepted (202)
    pub const ACCEPTED: Self = Self::new(202, "Accepted");
    /// No Content (204)
    pub const NO_CONTENT: Self = Self::new(204, "No Content");
    /// Bad Request (400)
    pub const BAD_REQUEST: Self = Self::new(400, "Bad Request");
    /// Unauthorized (401)
    pub const UNAUTHORIZED: Self = Self::new(401, "Unauthorized");
    /// Forbidden (403)
    pub const FORBIDDEN: Self = Self::new(403, "Forbidden");
    /// Not Found (404)
    pub const NOT_FOUND: Self = Self::new(404, "Not Found");
    /// Method Not Allowed (405)
    pub const METHOD_NOT_ALLOWED: Self = Self::new(405, "Method Not Allowed");
    /// Internal Server Error (500)
    pub const INTERNAL_SERVER_ERROR: Self = Self::new(500, "Internal Server Error");
    /// Not Implemented (501)
    pub const NOT_IMPLEMENTED: Self = Self::new(501, "Not Implemented");
    /// Bad Gateway (502)
    pub const BAD_GATEWAY: Self = Self::new(502, "Bad Gateway");
    /// Service Unavailable (503)
    pub const SERVICE_UNAVAILABLE: Self = Self::new(503, "Service Unavailable");
    /// Gateway Timeout (504)
    pub const GATEWAY_TIMEOUT: Self = Self::new(504, "Gateway Timeout");

    /// Get the status code
    pub fn code(&self) -> u16 {
        self.code
    }

    /// Get the status message
    pub fn message(&self) -> &'static str {
        self.message
    }

    /// Check if the status is informational (1xx)
    pub fn is_informational(&self) -> bool {
        self.code >= 100 && self.code < 200
    }

    /// Check if the status is success (2xx)
    pub fn is_success(&self) -> bool {
        self.code >= 200 && self.code < 300
    }

    /// Check if the status is redirect (3xx)
    pub fn is_redirect(&self) -> bool {
        self.code >= 300 && self.code < 400
    }

    /// Check if the status is client error (4xx)
    pub fn is_client_error(&self) -> bool {
        self.code >= 400 && self.code < 500
    }

    /// Check if the status is server error (5xx)
    pub fn is_server_error(&self) -> bool {
        self.code >= 500 && self.code < 600
    }

    /// Check if the status is an error (4xx or 5xx)
    pub fn is_error(&self) -> bool {
        self.is_client_error() || self.is_server_error()
    }
}

/// HTTP request
#[derive(Debug, Clone)]
pub struct HttpRequest {
    /// Method
    pub method: HttpMethod,
    /// URL
    pub url: String,
    /// Headers
    pub headers: HttpHeaders,
    /// Body
    pub body: Vec<u8>,
    /// Query parameters
    pub query: BTreeMap<String, String>,
}

impl HttpRequest {
    /// Create a new HTTP request
    pub fn new(method: HttpMethod, url: &str) -> Self {
        Self {
            method,
            url: url.to_string(),
            headers: HttpHeaders::new(),
            body: Vec::new(),
            query: BTreeMap::new(),
        }
    }

    /// Add a header
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.add(name, value);
        self
    }

    /// Set the body
    pub fn body(mut self, body: Vec<u8>) -> Self {
        self.body = body;
        self
    }

    /// Set the body from a string
    pub fn body_string(mut self, body: &str) -> Self {
        self.body = body.as_bytes().to_vec();
        self
    }

    /// Add a query parameter
    pub fn query_param(mut self, name: &str, value: &str) -> Self {
        self.query.insert(name.to_string(), value.to_string());
        self
    }

    /// Get the content length
    pub fn content_length(&self) -> usize {
        self.body.len()
    }

    /// Get the content type
    pub fn content_type(&self) -> Option<&str> {
        self.headers.get("Content-Type")
    }

    /// Parse a request from a string
    pub fn parse(data: &str) -> NetResult<Self> {
        let lines: Vec<&str> = data.lines().collect();
        if lines.is_empty() {
            return Err(NetError::HttpError);
        }

        // Parse request line
        let request_line = lines[0];
        let parts: Vec<&str> = request_line.split_whitespace().collect();
        if parts.len() < 3 {
            return Err(NetError::HttpError);
        }

        let method = HttpMethod::from_str(parts[0]).ok_or(NetError::HttpError)?;
        let url = parts[1].to_string();

        // Parse headers
        let mut headers = HttpHeaders::new();
        let mut body_start = 0;
        for (i, line) in lines.iter().enumerate().skip(1) {
            if line.is_empty() {
                body_start = i + 1;
                break;
            }
            if let Some(colon_pos) = line.find(':') {
                let name = line[..colon_pos].trim();
                let value = line[colon_pos + 1..].trim();
                headers.add(name, value);
            }
        }

        // Parse body
        let body = if body_start < lines.len() {
            lines[body_start..].join("\n").into_bytes()
        } else {
            Vec::new()
        };

        Ok(Self {
            method,
            url,
            headers,
            body,
            query: BTreeMap::new(),
        })
    }

    /// Format the request as a string
    pub fn to_string(&self) -> String {
        let mut s = format!("{} {} HTTP/1.1\r\n", self.method.as_str(), self.url);
        s.push_str(&self.headers.to_string());
        s.push_str("\r\n");
        if !self.body.is_empty() {
            if !self.headers.contains("Content-Length") {
                s.push_str(&format!("Content-Length: {}\r\n", self.body.len()));
            }
            s.push_str("\r\n");
            s.push_str(core::str::from_utf8(&self.body).unwrap_or(""));
        }
        s
    }
}

/// HTTP response
#[derive(Debug, Clone)]
pub struct HttpResponse {
    /// Status code
    pub status: HttpStatus,
    /// Headers
    pub headers: HttpHeaders,
    /// Body
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Create a new HTTP response
    pub fn new(status: HttpStatus) -> Self {
        Self {
            status,
            headers: HttpHeaders::new(),
            body: Vec::new(),
        }
    }

    /// Add a header
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.add(name, value);
        self
    }

    /// Set the body
    pub fn body(mut self, body: Vec<u8>) -> Self {
        self.body = body;
        self
    }

    /// Set the body from a string
    pub fn body_string(mut self, body: &str) -> Self {
        self.body = body.as_bytes().to_vec();
        self
    }

    /// Get the content length
    pub fn content_length(&self) -> usize {
        self.body.len()
    }

    /// Parse a response from a string
    pub fn parse(data: &str) -> NetResult<Self> {
        let lines: Vec<&str> = data.lines().collect();
        if lines.is_empty() {
            return Err(NetError::HttpError);
        }

        // Parse status line
        let status_line = lines[0];
        let parts: Vec<&str> = status_line.split_whitespace().collect();
        if parts.len() < 3 {
            return Err(NetError::HttpError);
        }

        let code = parts[1].parse::<u16>().map_err(|_| NetError::HttpError)?;
        let message = parts[2];

        // Parse headers
        let mut headers = HttpHeaders::new();
        let mut body_start = 0;
        for (i, line) in lines.iter().enumerate().skip(1) {
            if line.is_empty() {
                body_start = i + 1;
                break;
            }
            if let Some(colon_pos) = line.find(':') {
                let name = line[..colon_pos].trim();
                let value = line[colon_pos + 1..].trim();
                headers.add(name, value);
            }
        }

        // Parse body
        let body = if body_start < lines.len() {
            lines[body_start..].join("\n").into_bytes()
        } else {
            Vec::new()
        };

        Ok(Self {
            status: HttpStatus::new(code, message),
            headers,
            body,
        })
    }

    /// Format the response as a string
    pub fn to_string(&self) -> String {
        let mut s = format!("HTTP/1.1 {} {}\r\n", self.status.code, self.status.message);
        s.push_str(&self.headers.to_string());
        s.push_str("\r\n");
        if !self.body.is_empty() {
            if !self.headers.contains("Content-Length") {
                s.push_str(&format!("Content-Length: {}\r\n", self.body.len()));
            }
            s.push_str("\r\n");
            s.push_str(core::str::from_utf8(&self.body).unwrap_or(""));
        }
        s
    }

    /// Check if the response is successful
    pub fn is_success(&self) -> bool {
        self.status.is_success()
    }

    /// Check if the response is an error
    pub fn is_error(&self) -> bool {
        self.status.is_error()
    }
}

/// HTTP client
pub struct HttpClient {
    /// Default headers
    default_headers: HttpHeaders,
    /// Timeout in milliseconds
    timeout: u64,
}

impl HttpClient {
    /// Create a new HTTP client
    pub fn new() -> Self {
        Self {
            default_headers: HttpHeaders::new(),
            timeout: 30000, // 30 seconds
        }
    }

    /// Add a default header
    pub fn default_header(mut self, name: &str, value: &str) -> Self {
        self.default_headers.add(name, value);
        self
    }

    /// Set the timeout
    pub fn timeout(mut self, timeout: u64) -> Self {
        self.timeout = timeout;
        self
    }

    /// Send a request
    pub fn request(&self, request: HttpRequest) -> NetResult<HttpResponse> {
        // Parse URL
        let url = request.url.clone();
        let (host, port, path) = self.parse_url(&url)?;

        // Resolve hostname
        let ip = resolve_hostname(&host)?;

        // Connect to server
        let address = crate::socket::SocketAddress::new(ip, port);
        let stream = TcpStream::connect(&address)?;

        // Build request
        let mut req = request.clone();
        req.headers.add("Host", &host);
        req.headers.add("Connection", "close");
        req.url = path;

        // Add default headers
        for (name, value) in self.default_headers.all() {
            if !req.headers.contains(name) {
                req.headers.add(name, value);
            }
        }

        // Send request
        let request_data = req.to_string();
        stream.write(request_data.as_bytes())?;

        // Read response
        let mut response_data = Vec::new();
        let mut buffer = [0u8; 4096];

        loop {
            match stream.read(&mut buffer) {
                Ok(bytes) if bytes > 0 => {
                    response_data.extend_from_slice(&buffer[..bytes]);
                }
                Ok(_) => break,
                Err(e) => {
                    if e == NetError::WouldBlock {
                        continue;
                    }
                    return Err(e);
                }
            }
        }

        // Parse response
        let response_str = String::from_utf8(response_data)
            .map_err(|_| NetError::HttpError)?;
        HttpResponse::parse(&response_str)
    }

    /// Send a GET request
    pub fn get(&self, url: &str) -> NetResult<HttpResponse> {
        let request = HttpRequest::new(HttpMethod::Get, url);
        self.request(request)
    }

    /// Send a POST request
    pub fn post(&self, url: &str, body: &[u8]) -> NetResult<HttpResponse> {
        let request = HttpRequest::new(HttpMethod::Post, url)
            .body(body.to_vec())
            .header("Content-Type", "application/octet-stream");
        self.request(request)
    }

    /// Send a POST request with JSON body
    pub fn post_json(&self, url: &str, json: &str) -> NetResult<HttpResponse> {
        let request = HttpRequest::new(HttpMethod::Post, url)
            .body_string(json)
            .header("Content-Type", "application/json");
        self.request(request)
    }

    /// Send a PUT request
    pub fn put(&self, url: &str, body: &[u8]) -> NetResult<HttpResponse> {
        let request = HttpRequest::new(HttpMethod::Put, url)
            .body(body.to_vec())
            .header("Content-Type", "application/octet-stream");
        self.request(request)
    }

    /// Send a DELETE request
    pub fn delete(&self, url: &str) -> NetResult<HttpResponse> {
        let request = HttpRequest::new(HttpMethod::Delete, url);
        self.request(request)
    }

    /// Parse a URL into host, port, and path
    fn parse_url(&self, url: &str) -> NetResult<(String, u16, String)> {
        // Simple URL parsing
        let url = url.trim();

        // Check for scheme
        let (host_port, path) = if let Some(scheme_pos) = url.find("://") {
            let scheme = &url[..scheme_pos];
            let rest = &url[scheme_pos + 3..];

            // Validate scheme
            if scheme != "http" && scheme != "https" {
                return Err(NetError::InvalidAddress);
            }

            // Find path separator
            if let Some(slash_pos) = rest.find('/') {
                let host_part = &rest[..slash_pos];
                let path_part = &rest[slash_pos..];
                (host_part, path_part)
            } else {
                (rest, "/")
            }
        } else {
            // No scheme, assume http
            if let Some(slash_pos) = url.find('/') {
                let host_part = &url[..slash_pos];
                let path_part = &url[slash_pos..];
                (host_part, path_part)
            } else {
                (url, "/")
            }
        };

        // Parse host and port
        let (host, port) = if let Some(colon_pos) = host_port.rfind(':') {
            let host = &host_port[..colon_pos];
            let port_str = &host_port[colon_pos + 1..];
            let port = port_str.parse::<u16>().map_err(|_| NetError::InvalidPort)?;
            (host.to_string(), port)
        } else {
            (host_port.to_string(), 80)
        };

        Ok((host, port, path.to_string()))
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_method() {
        assert_eq!(HttpMethod::Get.as_str(), "GET");
        assert_eq!(HttpMethod::Post.as_str(), "POST");

        assert_eq!(HttpMethod::from_str("GET"), Some(HttpMethod::Get));
        assert_eq!(HttpMethod::from_str("POST"), Some(HttpMethod::Post));
        assert_eq!(HttpMethod::from_str("INVALID"), None);
    }

    #[test]
    fn test_http_headers() {
        let mut headers = HttpHeaders::new();
        headers.add("Content-Type", "text/plain");
        headers.add("Content-Length", "42");

        assert_eq!(headers.get("Content-Type"), Some("text/plain"));
        assert_eq!(headers.get("Content-Length"), Some("42"));
        assert_eq!(headers.len(), 2);

        let s = headers.to_string();
        assert!(s.contains("Content-Type: text/plain"));
        assert!(s.contains("Content-Length: 42"));
    }

    #[test]
    fn test_http_status() {
        let status = HttpStatus::OK;
        assert_eq!(status.code, 200);
        assert_eq!(status.message, "OK");
        assert!(status.is_success());

        let status = HttpStatus::NOT_FOUND;
        assert_eq!(status.code, 404);
        assert!(status.is_client_error());
        assert!(status.is_error());

        let status = HttpStatus::INTERNAL_SERVER_ERROR;
        assert!(status.is_server_error());
        assert!(status.is_error());
    }

    #[test]
    fn test_http_request() {
        let request = HttpRequest::new(HttpMethod::Get, "https://example.com")
            .header("Host", "example.com")
            .body_string("Hello, World!");

        assert_eq!(request.method, HttpMethod::Get);
        assert_eq!(request.url, "https://example.com");
        assert_eq!(request.content_length(), 13);
        assert_eq!(request.body, b"Hello, World!");
    }
}