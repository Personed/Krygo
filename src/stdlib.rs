//! Public standard-library signatures. Only symbols from this table can
//! become native runtime calls. They use the same checker as user functions.
use crate::ir::{Effect, Ty};

pub const MODULES: &[&str] = &[
    "random", "regex", "csv", "url", "uuid", "testing", "sync", "text", "math", "json", "fs",
    "http", "task", "time", "env", "path", "bytes", "encoding", "log",
];
pub struct Function {
    pub symbol: &'static str,
    pub params: Vec<Ty>,
    pub result: Ty,
    pub effect: Option<Effect>,
}
pub fn function(path: &str) -> Option<Function> {
    use Ty::{Bool, Float, Int, List, Named, Text};
    let json = || Named("Json".into(), vec![]);
    let request = || Named("HttpRequest".into(), vec![]);
    let bytes = || List(Box::new(Int));
    let rows = || List(Box::new(List(Box::new(Text))));
    let fields = || Ty::Map(Box::new(Text), Box::new(Text));
    let response = || Named("HttpResponse".into(), vec![]);
    let result = |t| Ty::result(t, Text);
    let (symbol, params, result, effect) = match path {
        "random::next" => ("random_next", vec![Int], Int, None),
        "random::range" => ("random_range", vec![Int, Int, Int], result(Int), None),
        "uuid::from_seed" => ("uuid_from_seed", vec![Int], Text, None),
        "uuid::parse" => ("uuid_parse", vec![Text], result(Text), None),
        "csv::parse" => ("csv_parse", vec![Text], result(rows()), None),
        "csv::stringify" => ("csv_stringify", vec![rows()], result(Text), None),
        "url::encode" => ("url_encode", vec![Text], Text, None),
        "url::decode" => ("url_decode", vec![Text], result(Text), None),
        "url::origin" => ("url_origin", vec![Text], result(Text), None),
        "url::path" => ("url_path", vec![Text], result(Text), None),
        "url::query" => ("url_query", vec![Text], result(Text), None),
        "regex::is_match" => ("regex_is_match", vec![Text, Text], result(Bool), None),
        "regex::find" => (
            "regex_find",
            vec![Text, Text],
            result(Ty::option(Text)),
            None,
        ),
        "env::get" => ("env_get", vec![Text], result(Text), Some(Effect::Env)),
        "time::now_ms" => ("now_ms", vec![], Int, Some(Effect::Clock)),
        "time::seconds" => ("time_seconds", vec![Int], Ty::option(Int), None),
        "time::minutes" => ("time_minutes", vec![Int], Ty::option(Int), None),
        "time::iso8601" => ("time_iso8601", vec![Int], Ty::option(Text), None),
        "time::sleep_ms" => ("time_sleep_ms", vec![Int], result(Int), Some(Effect::Clock)),
        "path::normalize" => ("path_normalize", vec![Text], result(Text), None),
        "path::join" => ("path_join", vec![Text, Text], result(Text), None),
        "path::parent" => ("path_parent", vec![Text], Ty::option(Text), None),
        "path::file_name" => ("path_file_name", vec![Text], Ty::option(Text), None),
        "path::extension" => ("path_extension", vec![Text], Ty::option(Text), None),
        "bytes::length" => ("bytes_length", vec![bytes()], result(Int), None),
        "bytes::read" => (
            "bytes_read",
            vec![Text],
            result(bytes()),
            Some(Effect::FileRead),
        ),
        "bytes::write" => (
            "bytes_write",
            vec![Text, bytes()],
            result(Int),
            Some(Effect::FileWrite),
        ),
        "encoding::to_hex" => ("encoding_to_hex", vec![bytes()], result(Text), None),
        "encoding::from_hex" => ("encoding_from_hex", vec![Text], result(bytes()), None),
        "encoding::to_base64" => ("encoding_to_base64", vec![bytes()], result(Text), None),
        "encoding::from_base64" => ("encoding_from_base64", vec![Text], result(bytes()), None),
        "encoding::to_utf8" => ("encoding_to_utf8", vec![Text], bytes(), None),
        "encoding::from_utf8" => ("encoding_from_utf8", vec![bytes()], result(Text), None),
        "log::info" => (
            "log_info",
            vec![Text, fields()],
            Ty::Unit,
            Some(Effect::Console),
        ),
        "log::warn" => (
            "log_warn",
            vec![Text, fields()],
            Ty::Unit,
            Some(Effect::Console),
        ),
        "log::error" => (
            "log_error",
            vec![Text, fields()],
            Ty::Unit,
            Some(Effect::Console),
        ),
        "http::route" => ("http_route", vec![request(), Text, Text], Bool, None),
        "http::bearer" => ("http_bearer", vec![request(), Text], Bool, None),
        "http::cancelled" => ("http_cancelled", vec![], Bool, Some(Effect::Clock)),
        "http::shutdown" => ("http_shutdown", vec![], Bool, Some(Effect::Clock)),
        "task::cancelled" => ("task_cancelled", vec![], Bool, None),
        "text::upper" => ("text_upper", vec![Text], Text, None),
        "text::lower" => ("text_lower", vec![Text], Text, None),
        "text::starts_with" => ("text_starts_with", vec![Text, Text], Bool, None),
        "text::ends_with" => ("text_ends_with", vec![Text, Text], Bool, None),
        "text::contains" => ("text_contains", vec![Text, Text], Bool, None),
        "text::replace" => ("text_replace", vec![Text, Text, Text], Text, None),
        "text::join" => ("text_join", vec![List(Box::new(Text)), Text], Text, None),
        "text::lines" => ("text_lines", vec![Text], List(Box::new(Text)), None),
        "math::min" => ("math_min", vec![Int, Int], Int, None),
        "math::max" => ("math_max", vec![Int, Int], Int, None),
        "math::abs" => ("math_abs", vec![Int], Ty::option(Int), None),
        "math::clamp" => ("math_clamp", vec![Int, Int, Int], Ty::option(Int), None),
        "math::sqrt" => ("math_sqrt", vec![Float], Ty::option(Float), None),
        "json::parse" => ("json_parse", vec![Text], result(json()), None),
        "json::stringify" => ("json_stringify", vec![json()], result(Text), None),
        "json::field" => ("json_field", vec![json(), Text], Ty::option(json()), None),
        "json::at" => ("json_at", vec![json(), Int], Ty::option(json()), None),
        "json::as_int" => ("json_int", vec![json()], Ty::option(Int), None),
        "json::as_float" => ("json_float", vec![json()], Ty::option(Float), None),
        "json::as_bool" => ("json_bool", vec![json()], Ty::option(Bool), None),
        "json::as_string" => ("json_string", vec![json()], Ty::option(Text), None),
        "fs::read" => ("fs_read", vec![Text], result(Text), Some(Effect::FileRead)),
        "fs::exists" => (
            "fs_exists",
            vec![Text],
            result(Bool),
            Some(Effect::FileRead),
        ),
        "fs::write" => (
            "fs_write",
            vec![Text, Text],
            result(Int),
            Some(Effect::FileWrite),
        ),
        "fs::create" => (
            "fs_create",
            vec![Text, Text],
            result(Int),
            Some(Effect::FileWrite),
        ),
        "http::text" => (
            "http_text",
            vec![Int, Text],
            Named("HttpReply".into(), vec![]),
            None,
        ),
        "http::html" => (
            "http_html",
            vec![Int, Text],
            Named("HttpReply".into(), vec![]),
            None,
        ),
        "http::json" => (
            "http_json",
            vec![Int, Text],
            Named("HttpReply".into(), vec![]),
            None,
        ),
        "http::get" => (
            "http_get",
            vec![Text],
            result(response()),
            Some(Effect::Network),
        ),
        "http::post" => (
            "http_post",
            vec![Text, Text],
            result(response()),
            Some(Effect::Network),
        ),
        _ => return None,
    };
    Some(Function {
        symbol,
        params,
        result,
        effect,
    })
}
