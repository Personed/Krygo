//! Public standard-library signatures. Only symbols from this table can
//! become native runtime calls. They use the same checker as user functions.
use crate::ir::{Effect, Ty};

pub const MODULES: &[&str] = &["text", "math", "json", "fs", "http", "task"];
pub struct Function {
    pub symbol: &'static str,
    pub params: Vec<Ty>,
    pub result: Ty,
    pub effect: Option<Effect>,
}
pub fn function(path: &str) -> Option<Function> {
    use Ty::{Bool, Float, Int, List, Named, Text};
    let json = || Named("Json".into(), vec![]);
    let response = || Named("HttpResponse".into(), vec![]);
    let result = |t| Ty::result(t, Text);
    let (symbol, params, result, effect) = match path {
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
