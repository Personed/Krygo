impl Runtime {
    fn http_route(&self, req: &Data_HttpRequest, method: &str, path: &str) -> bool {
        req.field_method == method && req.field_path == path
    }

    fn http_bearer(&self, req: &Data_HttpRequest, token: &str) -> bool {
        let Some((scheme, supplied)) = req
            .field_headers
            .get("authorization")
            .and_then(|header| header.split_once(' '))
        else {
            return false;
        };
        let core = token.trim_end_matches('=');
        if core.is_empty()
            || !core
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._~+/".contains(&b))
            || !scheme.eq_ignore_ascii_case("Bearer")
        {
            return false;
        }
        let supplied = supplied.trim_start_matches(' ');
        if supplied.len() != token.len() {
            return false;
        }
        supplied
            .bytes()
            .zip(token.bytes())
            .fold(0, |diff, (a, b)| diff | (a ^ b))
            == 0
    }
}
