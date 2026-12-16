//! Composes the expression evaluated in the page: inject the in-page library,
//! which is include_str!'d from probe.js, then call one op on it.

use serde_json::Value;

pub const LIB: &str = include_str!("probe.js");

pub fn call(op: &str, args: &Value) -> String {
    let mut s = String::with_capacity(LIB.len() + 256);
    s.push_str("(() => { ");
    s.push_str(LIB);
    s.push_str("\n try { return JSON.stringify({ ok: true, data: __bc.");
    s.push_str(op);
    s.push('(');
    s.push_str(&args.to_string());
    s.push_str(") }); } catch (e) { return JSON.stringify({ ok: false, error: String((e && e.message) || e) }); } })()");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn call_wraps_the_op_and_survives_a_throw() {
        let expr = call("scan", &json!({ "max": 5 }));
        assert!(expr.contains("__bc.scan({\"max\":5})"), "{expr}");
        assert!(expr.contains("catch (e)"), "a throw must come back as JSON, not as a transport failure");
        assert!(expr.contains("ok: false"));
    }

    #[test]
    fn the_library_is_inlined_once_per_call() {
        // Each eval is stateless: a page navigation cannot leave a stale handle.
        let expr = call("sig", &json!({}));
        assert_eq!(expr.matches("const __bc = (() =>").count(), 1);
    }
}
