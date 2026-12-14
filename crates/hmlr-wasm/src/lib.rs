//! HMLR Ultra-Lean WebAssembly Runtime (<50KB)
//! Native edge execution target for Cloudflare Workers, browsers, and DevTools.

use hmlr_core::{eval_fx_expr, DiagnosticEngine, HIREnv, HIREvaluator, HIRNode, HIRVal, MXParser};

#[no_mangle]
pub extern "C" fn hmlr_version() -> u32 {
    170 // Version 1.7.0 encoded as integer
}

#[no_mangle]
pub extern "C" fn hmlr_parse_mx_len(ptr: *const u8, len: usize) -> usize {
    if ptr.is_null() || len == 0 {
        return 0;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    if let Ok(source) = std::str::from_utf8(slice) {
        let doc = MXParser::parse(source);
        doc.tables.len() + doc.pins.len()
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn hmlr_diag_htmx_count(ptr: *const u8, len: usize) -> usize {
    if ptr.is_null() || len == 0 {
        return 0;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    if let Ok(html) = std::str::from_utf8(slice) {
        DiagnosticEngine::validate_htmx_template(html).len()
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn hmlr_eval_fx_number(ptr: *const u8, len: usize) -> f64 {
    if ptr.is_null() || len == 0 {
        return f64::NAN;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    if let Ok(expr) = std::str::from_utf8(slice) {
        match eval_fx_expr(expr) {
            Ok(HIRVal::Number(n)) => n,
            _ => f64::NAN,
        }
    } else {
        f64::NAN
    }
}

#[no_mangle]
pub extern "C" fn hmlr_eval_add(a: f64, b: f64) -> f64 {
    let mut env = HIREnv::new();
    let expr = HIRNode::BinOp {
        op: "+".to_string(),
        left: Box::new(HIRNode::Const(HIRVal::Number(a))),
        right: Box::new(HIRNode::Const(HIRVal::Number(b))),
    };
    match HIREvaluator::eval(&expr, &mut env) {
        Ok(HIRVal::Number(res)) => res,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_exports_work() {
        assert_eq!(hmlr_version(), 170);
        assert_eq!(hmlr_eval_add(19.0, 23.0), 42.0);

        let mx = b"@pin hero (1.0, 2.0)\n";
        assert_eq!(hmlr_parse_mx_len(mx.as_ptr(), mx.len()), 1);

        let bad_html = br#"<div hx-bolt-text="count" hx-on:click="htmx.defineExtension()"></div>"#;
        assert_eq!(hmlr_diag_htmx_count(bad_html.as_ptr(), bad_html.len()), 2);

        let fx = b"let x = 21 in x * 2";
        assert_eq!(hmlr_eval_fx_number(fx.as_ptr(), fx.len()), 42.0);
    }
}
